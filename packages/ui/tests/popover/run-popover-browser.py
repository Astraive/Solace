#!/usr/bin/env python3
"""Original UI-008 real sandboxed Chromium fixture; no editor/agent/AT speech claim."""
from argparse import ArgumentParser
import hashlib, importlib.metadata, json, os, subprocess, threading, sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
UI = HERE.parents[1]
ROOT = HERE.parents[3]
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
CHROMIUM_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
DOCS = {
    "@ui-sdk/react/docs/components/popover.md":"79e42220d79301271072e6b4d52dd9f707e3bd53be0c9c21e6c982aa4e2fe5f9",
    "@ui-sdk/react/docs/popups.md":"1bc4bfae7e1e1373dfdcd041bf317f975c375ba95b9a387ab5754cf81d2ded94",
    "@ui-sdk/react/docs/styling-and-animation.md":"00e9dcdb986241077f1432aef9fc104c78b0f899e806bc5aa41e867f72dd7cda",
    "@ui-sdk/react/docs/agents.md":"db81f6251105d139c36339afe9c0d51c42b241715492a4b470b91114060bd76a",
    "@ui-sdk/react/dist/popover.d.ts":"3a750e7624b507c85289d72e754f0c92bab077d360067012fec58ea19505e7b4",
    "@ui-sdk/core/dist/components/popover/popover.d.ts":"9691b68e8ae2ff14cc0a84f72720d0d54aa78ed2ef1b78a5703a68928c3f1b47",
}

def require(condition, reason):
    if not condition: raise RuntimeError(reason)

def pin(path):
    data=path.read_bytes()
    return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}

def source_identity():
    def git(*args): return subprocess.check_output(["git",*args],cwd=ROOT,text=True).strip()
    def source_bytes(revision,name):
        return subprocess.check_output(["git","show",revision+":"+name],cwd=ROOT)
    def bytes_pin(data):return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
    def checked_local(name,expected):
        path=ROOT/name
        require(path.resolve().is_relative_to(ROOT) and path.is_file() and not path.is_symlink() and pin(path)==expected,"joined-source-pin")
        return expected
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    historic_path=HERE/"provenance.json";historic=json.loads(historic_path.read_bytes())
    admission_path=HERE/"joined-admission-v1.json";admission_pin=pin(admission_path)
    require(admission_pin=={"bytes":4694,"sha256":"0c069bacfbe08a7622d895c57abeb598366c5aae2fa0cc4fa357b416ca6e317a"},"independent-joined-admission")
    admission=json.loads(admission_path.read_bytes())
    require(admission["schema"]=="solace.ui008-joined-admission.v1" and admission["issue"]==219 and admission["status"]=="Not run","joined-admission-scope")
    require(historic["issue"]==219 and historic["target"]=="original-local-react-popover-browser-v1" and
      pin(historic_path)==admission["historical"]["provenance"],"exact-historical-provenance")
    # Historic original source is distinct. Only its accepted Git base is
    # required to be present on a public replay; c2f6 local evidence remains
    # an explicitly pinned historical identity, not a current Git claim.
    old=historic["acceptedSource"];base=admission["acceptedSource"]
    for accepted in (old,base):
        require(git("rev-parse",accepted["revision"]+"^{tree}")==accepted["tree"] and
          subprocess.run(["git","merge-base","--is-ancestor",accepted["revision"],"HEAD"],cwd=ROOT).returncode==0,"exact-accepted-tree")
    prior=historic["acceptedSourcePins"];current=admission["acceptedSourcePins"]
    require(set(prior)==set(current)=={"bun.lock","docs/design/interaction-state-matrix.md","docs/design/monochrome-token-contract.md","docs/standards/design-system.md","packages/ui/package.json",
      "packages/ui/src/ThemeProvider.tsx","packages/ui/src/theme.css","packages/ui/src/token-data.ts","packages/ui/src/tokens.ts"},"exact-accepted-inventory")
    require(prior["bun.lock"]["sha256"]==old["bunLockSha256"] and current["bun.lock"]["sha256"]==base["bunLockSha256"],"distinct-lock-identities")
    pins={}
    for name,expected in prior.items():
        require(bytes_pin(source_bytes(old["revision"],name))==expected,"historical-accepted-input")
        require(bytes_pin(source_bytes(base["revision"],name))==current[name],"joined-accepted-input")
        if name not in {"bun.lock","packages/ui/package.json"}:require(current[name]==expected,"preserved-historical-input")
        if name!="packages/ui/package.json":pins[name]=checked_local(name,current[name])
    # Only these exact reviewed registrations differ from accepted current
    # base. Check both byte identities and the actual additive JSON delta.
    registration=admission["registrationPins"]
    additions={"packages/ui/tsconfig.web.json":["src/Popover.tsx"],"packages/ui/tsconfig.web-test.json":["src/Popover.tsx","tests/popover-focus.test.tsx","tests/popover/fixture.tsx"]}
    require(set(registration)=={"packages/ui/package.json",*additions},"exact-registration-inventory")
    for name,item in registration.items():
        raw=source_bytes(base["revision"],name)
        require(bytes_pin(raw)==item["before"],"registration-before-pin")
        if name=="packages/ui/package.json":require(item["before"]==current[name],"package-before-pin")
        pins[name]=checked_local(name,item["after"]);expected=json.loads(raw)
        if name=="packages/ui/package.json":
            require("./popover" not in expected["exports"] and "./popover.css" not in expected["exports"],"registration-duplicate")
            expected["exports"].update({"./popover":"./src/Popover.tsx","./popover.css":"./src/popover.css"})
            require("tests/popover-focus.test.tsx" not in expected["scripts"]["test"].split(),"registration-test-duplicate")
            expected["scripts"]["test"]+=" tests/popover-focus.test.tsx"
        else:
            require(not set(additions[name])&set(expected["include"]),"registration-config-duplicate")
            expected["include"].extend(additions[name])
        require(json.loads((ROOT/name).read_bytes())==expected,"exact-additive-registration")
    immutable=admission["fixturePins"]
    unchanged={"packages/ui/src/Popover.tsx","packages/ui/src/popover.css","packages/ui/tests/popover/expectations-v1.json","packages/ui/tests/popover/fixture.html","packages/ui/tests/popover/tsconfig.json"}
    adapted={"packages/ui/tests/popover-focus.test.tsx","packages/ui/tests/popover/fixture.tsx"}
    require(set(immutable)==unchanged|adapted,"exact-current-fixture-inventory")
    for name,expected in immutable.items():
        if name in unchanged:require(historic["sourcePins"][name]==expected,"unchanged-original-fixture")
        pins[name]=checked_local(name,expected)
    require(pin(HERE/"expectations-v1.json")==admission["historical"]["expectations"],"exact-original-expectations")
    proc_path=HERE/"joined-procedure-v1.json";proced=json.loads(proc_path.read_bytes())
    require(proced["schema"]=="solace.ui008-joined-procedure.v1" and proced["issue"]==219 and proced["admission"]==admission_pin,"joined-procedure-scope")
    runner_name=str(Path(__file__).resolve().relative_to(ROOT))
    pins[runner_name]=checked_local(runner_name,proced["runner"])
    for path in (historic_path,admission_path,proc_path):pins[str(path.relative_to(ROOT))]=pin(path)
    return {"revision":git("rev-parse","HEAD"),"tree":git("rev-parse","HEAD^{tree}"),"pins":pins,"acceptedSource":base,
      "historicalSource":admission["historical"],"registrationSource":admission["registrationSource"],"joinedAdmission":admission_pin}

def public_styles(bun,out,pins):
    # Resolve exactly the declared self-reference style exports inside the
    # package. A relative-only result keeps incidental local paths out of
    # the actual receipt. Serve those verified bytes, not another CSS file.
    script="""import {relative} from 'node:path'; const entries=['solace-ui/theme.css','solace-ui/popover.css']; console.log(JSON.stringify(Object.fromEntries(entries.map(entry=>[entry,relative(process.cwd(),Bun.resolveSync(entry,process.cwd()))]))));"""
    p=subprocess.run([str(bun),"--eval",script],cwd=UI,capture_output=True,timeout=30)
    log=out/"public-style-resolution.log";log.write_bytes(p.stdout+p.stderr)
    require(p.returncode==0 and not p.stderr,"public-style-resolver")
    observed=json.loads(p.stdout);expected={"solace-ui/theme.css":"src/theme.css","solace-ui/popover.css":"src/popover.css"}
    require(observed==expected,"public-style-role")
    result={}
    for entry,relative in observed.items():
        path=UI/relative;repo_path=str(path.relative_to(ROOT))
        require(path.is_file() and not path.is_symlink() and pin(path)==pins[repo_path],"public-style-pin")
        result[entry]={"path":repo_path,"identity":pin(path)}
    return result,{"id":"public-style-resolution","exitCode":p.returncode,"log":pin(log)}

def dependencies():
    result={}
    for name,version in (("@ui-sdk/core","0.1.0-beta.26"),("@ui-sdk/react","0.1.0-beta.26"),("react","19.3.1"),("react-dom","19.3.1")):
        manifest=(UI/"node_modules"/name/"package.json").resolve(strict=True)
        value=json.loads(manifest.read_text())
        require(manifest.is_relative_to(ROOT) and value["name"]==name and value["version"]==version and f"{name}@{version}" in (ROOT/"bun.lock").read_text(),"dependency-identity")
        identity=pin(manifest)
        expected={"@ui-sdk/core":"059d00c4cb3d031dd931bae3165d056a1f46f1d2f47a7cec7dbc45c5aad6905c","@ui-sdk/react":"547b8f1654bd2946dd8923b2d184a91e32106e0aafd251fa4009afb64f4b44d4"}
        require(name not in expected or identity["sha256"]==expected[name],"installed-sdk-manifest")
        result[name]={"version":version,"manifest":identity}
    docs={name:pin((UI/"node_modules"/name).resolve(strict=True)) for name in DOCS}
    require(all(docs[name]["sha256"]==digest for name,digest in DOCS.items()),"installed-doc-identity")
    return {"packages":result,"reviewedDocs":docs,"decision":"actual named SDK popover composition, Solace concrete scoped host and finalFocus none; no agent bridge"}

OBSERVE="""el => {
 const box=el.getBoundingClientRect(), css=getComputedStyle(el), active=document.activeElement;
 const triggerId=active?.id||null;
 return {rect:{left:box.left,top:box.top,right:box.right,bottom:box.bottom,width:box.width,height:box.height},
 viewport:{width:innerWidth,height:innerHeight}, available:{width:css.getPropertyValue('--available-width'),height:css.getPropertyValue('--available-height')},
 scroll:{top:el.scrollTop,height:el.scrollHeight,client:el.clientHeight},
 side:el.getAttribute('data-side'),align:el.getAttribute('data-align'),role:el.getAttribute('role'),modal:el.getAttribute('aria-modal'),
 labelledBy:el.getAttribute('aria-labelledby'),describedBy:el.getAttribute('aria-describedby'),activeId:triggerId,activeInside:el.contains(active),
 theme:el.closest('[data-solace-theme]')?.getAttribute('data-solace-theme')||null,parent:el.parentElement?.id||null,localHost:el.parentElement?.hasAttribute('data-solace-popover-local-host')||false,
 nativeTopLayer:el.matches(':popover-open'), background:css.backgroundColor,color:css.color, transition:css.transitionDuration, animation:css.animationDuration,
 documentTheme:[document.documentElement.getAttribute('data-solace-theme'),document.body.getAttribute('data-solace-theme')],
 bodyOverflow:getComputedStyle(document.body).overflow, outsideColor:getComputedStyle(document.querySelector('#outside-color')).color,
 outsideBackground:getComputedStyle(document.querySelector('#outside-color')).backgroundColor,
 forced:matchMedia('(forced-colors: active)').matches, reduced:matchMedia('(prefers-reduced-motion: reduce)').matches};
}"""
HIT="""el => {const b=el.getBoundingClientRect(), p=el.closest('.solace-popover-panel'), pb=p.getBoundingClientRect(),
 x=(b.left+b.right)/2,y=(b.top+b.bottom)/2, hit=document.elementFromPoint(x,y);
 return {rect:{left:b.left,top:b.top,right:b.right,bottom:b.bottom},active:document.activeElement===el,
 within:b.top>=pb.top-1&&b.bottom<=pb.bottom+1&&b.left>=pb.left-1&&b.right<=pb.right+1,
 hit:hit===el||el.contains(hit),scroll:p.scrollTop};}"""

def loaded(page,origin):
    page.goto(origin,wait_until="load")
    page.wait_for_function("!!window.popoverFixture")

def trigger(page,label): return page.get_by_role("button",name=label,exact=True)
def dialog(page,title): return page.get_by_role("dialog",name=title,exact=True)
def settle(page): page.evaluate("() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))")
def active_id(page): return page.evaluate("document.activeElement?.id || null")
def count(page): return page.locator(".solace-popover-panel").count()
def clear_trace(page): page.evaluate("window.popoverFixture.clear()")
def trace(page): return page.evaluate("window.popoverFixture.events()")
def apply(page,step): page.evaluate("step => window.popoverFixture.apply(step)",step)

def open_keyboard(page,label,title,key="Enter"):
    button=trigger(page,label); button.focus(); page.keyboard.press(key)
    panel=dialog(page,title);panel.wait_for(state="visible")
    page.wait_for_function("() => Boolean(document.activeElement?.closest('.solace-popover-panel'))")
    require(button.get_attribute("aria-expanded")=="true","trigger-expanded")
    obs=panel.evaluate(OBSERVE);require(obs["role"]=="dialog" and obs["modal"]!="true" and obs["labelledBy"] and obs["nativeTopLayer"],"named-nonmodal-top-layer")
    rect=obs["rect"];v=obs["viewport"]
    require(rect["width"]>0 and rect["height"]>0 and rect["left"]>=-1 and rect["top"]>=-1 and rect["right"]<=v["width"]+1 and rect["bottom"]<=v["height"]+1,"panel-viewport-reachable")
    require(obs["documentTheme"]==[None,None],"global-theme-mutation")
    return button,panel,obs

def close_restore(page,button,panel,kind):
    identity=button.get_attribute("id");clear_trace(page)
    if kind=="escape":page.keyboard.press("Escape")
    else:panel.get_by_role("button",name="Close",exact=True).click()
    panel.wait_for(state="detached"); page.wait_for_function("id => document.activeElement?.id === id",arg=identity)
    events=trace(page)
    require(events.count(identity)==1 and button.get_attribute("aria-expanded")=="false","restore-same-trigger-once")
    return {"active":active_id(page),"events":events,"restoreCount":events.count(identity),"remainingPanels":count(page)}

def malformed_control(page,receipt,mode):
    label="Malformed "+mode+" trigger";title="Malformed "+mode+" panel"
    button=trigger(page,label);button.focus();page.keyboard.press("Enter");settle(page)
    row={"id":"malformed-"+mode+"-scope-refused","panels":count(page),"triggerExpanded":button.get_attribute("aria-expanded"),
         "triggerId":button.get_attribute("id"),"active":active_id(page),
         "triggerNearest":button.evaluate("el=>el.closest('[data-solace-theme]')?.getAttribute('data-solace-theme')"),
         "malformedHostNearest":page.locator('#malformed-host').evaluate("el=>el.closest('[data-solace-theme]')?.getAttribute('data-solace-theme')")}
    receipt["observations"].append(row)
    require(row["malformedHostNearest"]=="unsupported" and row["triggerNearest"]==("light" if mode=="host" else "unsupported"),"malformed-fixture-identity")
    require(row["panels"]==0 and row["triggerExpanded"]=="false" and row["active"]==row["triggerId"],"malformed-nearest-scope-refused")

def main():
    parser=ArgumentParser();parser.add_argument("--browser-executable",type=Path,required=True);parser.add_argument("--bun-executable",type=Path,required=True);parser.add_argument("--receipt-dir",type=Path,required=True);parser.add_argument("--case-set",choices=("all","malformed-scope"),default="all");args=parser.parse_args()
    out=args.receipt_dir.resolve();require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-receipt-dir");out.mkdir()
    receipt={"schema":"solace.ui008-popover-browser.v1","actualStatus":"Not run","browserExecuted":False,
        "scope":"Original local React actual pinned Chromium native nonmodal popover geometry/focus/AX and scoped host ownership only; no editor/agent operation, physical AT speech, other platforms or performance claim.","observations":[],"steps":[],"caseSet":args.case_set}
    stage="optimized-python-refused";server=None
    try:
        require(__debug__,stage);stage="source-identity";receipt["source"]=source_identity()
        oracle=json.loads((HERE/"expectations-v1.json").read_text());require(oracle["fixtureId"]=="ui008-original-anchored-popover-v1" and oracle["revision"]==2,"fixture-id");receipt["fixture"]=pin(HERE/"expectations-v1.json")
        stage="tool-prerequisite";bun=args.bun_executable.resolve(strict=True);binary=args.browser_executable.resolve(strict=True)
        require(pin(bun)["sha256"]==BUN_SHA and subprocess.check_output([str(bun),"--revision"],text=True).strip()=="1.5.0+9749a871a","bun-identity")
        require(pin(binary)["sha256"]==CHROMIUM_SHA and importlib.metadata.version("playwright")=="1.62.0","browser-identity")
        receipt.update({"bunArtifact":pin(bun),"browserArtifact":pin(binary),"bunRevision":"1.5.0+9749a871a","playwright":"1.62.0","dependencies":dependencies()})
        stage="actual-fixture-build";proc=subprocess.run([str(bun),"build",str(HERE/"fixture.tsx"),"--target=browser","--format=esm","--production","--outfile",str(out/"fixture.js"),"--metafile="+str(out/"metafile.json")],cwd=UI,env=dict(os.environ,NODE_ENV="production"),capture_output=True,timeout=60)
        (out/"build.log").write_bytes(proc.stdout+proc.stderr);receipt["steps"].append({"id":stage,"exitCode":proc.returncode,"log":pin(out/"build.log")});require(proc.returncode==0,stage)
        meta=json.loads((out/"metafile.json").read_text());inputs=set(meta["inputs"])
        require({"tests/popover/fixture.tsx","src/Popover.tsx","src/ThemeProvider.tsx"}<=inputs and any("@ui-sdk/react" in path and "/popover.js" in path for path in inputs) and any("@ui-sdk/core" in path and "/popover/popover.js" in path for path in inputs),"actual-sdk-fixture-closure")
        require(not any("packages/sdk/" in path or "packages/icons/" in path or "solace-wasm" in path for path in inputs) and len(meta["outputs"])==1 and not next(iter(meta["outputs"].values()))["imports"],"closed-asset-editor-boundary")
        receipt["artifact"]={"js":pin(out/"fixture.js"),"metafile":pin(out/"metafile.json"),"inputCount":len(inputs),"sdkCoreAndReact":True,"outputImports":0}
        stage="public-style-resolution";styles,step=public_styles(bun,out,receipt["source"]["pins"]);receipt["publicStyles"]=styles;receipt["steps"].append(step)
        served={"/":((HERE/"fixture.html").read_bytes(),"text/html; charset=utf-8"),"/fixture.js":((out/"fixture.js").read_bytes(),"text/javascript; charset=utf-8"),"/theme.css":((ROOT/styles["solace-ui/theme.css"]["path"]).read_bytes(),"text/css; charset=utf-8"),"/popover.css":((ROOT/styles["solace-ui/popover.css"]["path"]).read_bytes(),"text/css; charset=utf-8")}
        receipt["served"]={name:{"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest(),"mime":mime} for name,(data,mime) in served.items()}
        actual_requests=[]
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_):pass
            def do_GET(self):
                if self.path=="/favicon.ico":self.send_response(204);self.end_headers();return
                if self.path not in served:self.send_error(404);return
                data,mime=served[self.path];actual_requests.append(self.path);self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(data)));self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(data)
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler);threading.Thread(target=server.serve_forever,daemon=True).start();origin=f"http://127.0.0.1:{server.server_address[1]}"
        allowed={origin+path for path in served}|{origin+"/favicon.ico"};errors=[];console=[];requests=[]
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            stage="actual-browser-launch";browser=pw.chromium.launch(executable_path=str(binary),headless=True,chromium_sandbox=True,args=["--enable-automation"],timeout=60000)
            try:
                argv=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),"actual-sandbox")
                receipt.update({"actualStatus":"Fail","browserExecuted":True,"version":browser.version,"sandboxActualArgsVerified":True})
                def fail_observation(page):
                    if sys.exc_info()[0] is None:return
                    try:
                        receipt["failureObservation"]=page.evaluate("() => ({active:document.activeElement?.outerHTML.slice(0,400), panels:[...document.querySelectorAll('.solace-popover-panel')].map(x=>({html:x.outerHTML.slice(0,700),rect:x.getBoundingClientRect().toJSON()})),events:window.popoverFixture?.events()})")
                        page.screenshot(path=str(out/"failure.png"));receipt["failureScreenshot"]=pin(out/"failure.png")
                    except Exception:pass
                def context(viewport,forced=False):
                    ctx=browser.new_context(viewport=viewport,device_scale_factor=1,forced_colors="active" if forced else "none",reduced_motion="reduce" if forced else "no-preference",color_scheme="light")
                    ctx.route("**/*",lambda route:route.continue_() if route.request.url in allowed else route.abort())
                    page=ctx.new_page();page.on("request",lambda req:requests.append(req.url));page.on("pageerror",lambda error:errors.append(str(error)));page.on("console",lambda m:console.append({"type":m.type,"text":m.text}) if m.type in ("error","warning") else None);loaded(page,origin);return ctx,page
                if args.case_set=="malformed-scope":
                    ctx,page=context(oracle["viewports"][1])
                    try:
                        for mode in ("host","anchor"):
                            stage="malformed-"+mode+"-scope-refused";malformed_control(page,receipt,mode)
                    finally:fail_observation(page);ctx.close()
                else:
                    for viewport in oracle["viewports"]:
                        ctx,page=context(viewport)
                        try:
                            for index,edge in enumerate(oracle["edgeLabels"]):
                                stage=f'edge-{viewport["width"]}-{edge}';button,panel,obs=open_keyboard(page,edge+" trigger",edge+" panel","Space" if index%2 else "Enter")
                                row={"id":stage,"open":obs,"ax":panel.aria_snapshot()};receipt["observations"].append(row)
                                require(obs["activeId"]==edge+"-first" and obs["localHost"] and obs["theme"]=="light" and obs["describedBy"],"edge-first-focus-theme-description")
                                require(obs["background"]==oracle["light"]["background"] and obs["color"]==oracle["light"]["text"],"edge-paint")
                                page.keyboard.press("Tab");last=page.locator("#"+edge+"-last");page.wait_for_function("id=>document.activeElement?.id===id",arg=edge+"-last");row["lastControl"]=last.evaluate(HIT)
                                require(row["lastControl"]["active"] and row["lastControl"]["within"] and row["lastControl"]["hit"] and row["lastControl"]["scroll"]>0,"last-control-reachable")
                                if viewport["width"]==360 and index==3: page.screenshot(path=str(out/"edge-small.png"));row["screenshot"]=pin(out/"edge-small.png")
                                row["close"]=close_restore(page,button,panel,"escape");require(row["close"]["remainingPanels"]==0,"edge-cleanup")
                        finally:fail_observation(page);ctx.close()
                    ctx,page=context(oracle["viewports"][1]);
                    try:
                        stage="explicit-close";button,panel,obs=open_keyboard(page,"Owner trigger","Owner panel");receipt["observations"].append({"id":stage,"open":obs,"close":close_restore(page,button,panel,"close")})
                        stage="outside-focusable";button,panel,obs=open_keyboard(page,"Owner trigger","Owner panel");clear_trace(page);page.locator("#outside").click();panel.wait_for(state="detached");require(active_id(page)=="outside" and page.locator("#outside-count").inner_text()=="1","outside-preserved")
                        receipt["observations"].append({"id":stage,"active":active_id(page),"outsideClicks":1,"events":trace(page),"panels":count(page)})
                        stage="tab-leaves-nonmodal";button,panel,obs=open_keyboard(page,"Owner trigger","Owner panel");page.keyboard.press("Tab");page.keyboard.press("Tab");page.keyboard.press("Tab");panel.wait_for(state="detached");require(active_id(page)=="editor-neighbor","tab-outside-reachable");receipt["observations"].append({"id":stage,"active":active_id(page),"panels":count(page)})
                        for mode,remove,restore in (("anchor-removal","remove-anchor","return-anchor"),("owner-removal","remove-wrapper","return-wrapper"),("disabled-anchor","disable-anchor","enable-anchor")):
                            stage=mode;button,panel,obs=open_keyboard(page,"Owner trigger","Owner panel");identity=button.get_attribute("id");page.evaluate("window.popoverFixture.captureTrigger('Owner trigger')");clear_trace(page);apply(page,remove);panel.wait_for(state="detached");settle(page)
                            before=page.evaluate("window.popoverFixture.captured()");events=trace(page);active=active_id(page)
                            require(identity not in events and "editor-neighbor" not in events and active!="editor-neighbor" and count(page)==0,"removed-anchor-no-fallback")
                            require(before["connected"]==(mode=="disabled-anchor"),"actual-anchor-lifetime")
                            apply(page,restore);settle(page);fresh=page.evaluate("window.popoverFixture.captured()");require(fresh["currentSame"]==(mode=="disabled-anchor") and trigger(page,"Owner trigger").get_attribute("aria-expanded")=="false" and count(page)==0,"replacement-not-reopened")
                            receipt["observations"].append({"id":stage,"before":before,"after":fresh,"events":events,"active":active,"panels":count(page)})
                        stage="same-scope-portal";button,panel,obs=open_keyboard(page,"Portal trigger","Portal panel");require(obs["parent"]=="same-scope-host" and not obs["localHost"] and obs["theme"]=="light","portal-owner")
                        receipt["observations"].append({"id":stage,"open":obs,"close":close_restore(page,button,panel,"escape")})
                        stage="portal-host-removal";button,panel,obs=open_keyboard(page,"Portal trigger","Portal panel");clear_trace(page);apply(page,"remove-host");panel.wait_for(state="detached");settle(page);require(count(page)==0 and trigger(page,"Portal trigger").get_attribute("aria-expanded")=="false" and page.locator("#same-scope-host").count()==0,"portal-removal-no-fallback");receipt["observations"].append({"id":stage,"events":trace(page),"active":active_id(page),"panels":count(page)});apply(page,"return-host")
                        stage="foreign-scope-refused";button=trigger(page,"Foreign trigger");button.focus();page.keyboard.press("Enter");settle(page);require(count(page)==0 and button.get_attribute("aria-expanded")=="false" and active_id(page)==button.get_attribute("id"),"foreign-scope-refused");receipt["observations"].append({"id":stage,"panels":count(page),"active":active_id(page)})
                        for mode in ("host","anchor"):
                            stage="malformed-"+mode+"-scope-refused";malformed_control(page,receipt,mode)
                        stage="dark-local";button,panel,obs=open_keyboard(page,"Dark local trigger","Dark local panel");require(obs["theme"]=="dark" and obs["localHost"] and obs["background"]==oracle["dark"]["background"] and obs["color"]==oracle["dark"]["text"],"dark-local-paint");receipt["observations"].append({"id":stage,"open":obs,"close":close_restore(page,button,panel,"escape")})
                        stage="nested-opposite-theme";trigger(page,"Outer vendor trigger").click();outer=dialog(page,"Outer vendor panel");outer.wait_for(state="visible");button,panel,obs=open_keyboard(page,"Nested local trigger","Nested local panel");require(obs["theme"]=="dark" and obs["localHost"] and obs["parent"]!="same-scope-host" and obs["background"]==oracle["dark"]["background"] and outer.is_visible(),"nested-portal-no-inheritance");row={"id":stage,"open":obs,"outerStillOpen":True,"close":close_restore(page,button,panel,"escape")};require(outer.is_visible(),"nested-close-preserves-outer");outer.get_by_role("button",name="Outer close").click();outer.wait_for(state="detached");receipt["observations"].append(row)
                        require(page.locator("#editor-text").input_value()=="Original draft" and page.locator("#outside-color").evaluate("el=>({color:getComputedStyle(el).color,background:getComputedStyle(el).backgroundColor})")==oracle["outside"],"outside-authoring-unchanged")
                    finally:fail_observation(page);ctx.close()
                    ctx,page=context(oracle["viewports"][0],True)
                    try:
                        stage="reduced-forced";button,panel,obs=open_keyboard(page,"north-west trigger","north-west panel");require(obs["forced"] and obs["reduced"] and obs["transition"]=="0s" and obs["animation"]=="0s","reduced-motion-actual")
                        page.screenshot(path=str(out/"forced-reduced.png"));row={"id":stage,"open":obs,"screenshot":pin(out/"forced-reduced.png"),"close":close_restore(page,button,panel,"escape")};receipt["observations"].append(row)
                    finally:fail_observation(page);ctx.close()
                stage="local-clean-browser";receipt.update({"allRequestsLocal":all(r in allowed for r in requests),"requestPaths":[urlsplit(r).path for r in requests],"servedPaths":actual_requests,"pageErrors":errors,"console":console})
                require(receipt["allRequestsLocal"] and not errors and not console and set(actual_requests)==set(served),stage)
            finally:browser.close()
        stage="source-recheck";require(source_identity()==receipt["source"],stage);receipt["sourceUnchanged"]=True;receipt["actualStatus"]="Pass"
    except Exception as exc:
        receipt["failureStage"]=stage
        receipt["failureCode"]=str(exc) if isinstance(exc,RuntimeError) and len(str(exc))<100 and "\n" not in str(exc) else type(exc).__name__
        if "errors" in locals():receipt.update({"pageErrors":errors,"console":console,"requestPaths":[urlsplit(r).path for r in requests],"servedPaths":actual_requests})
        print(f'{stage}: {exc}')
    finally:
        if server:server.shutdown();server.server_close()
        (out/"receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print("UI-008 actual browser: "+receipt["actualStatus"])
    if receipt["actualStatus"]!="Pass":raise SystemExit(1)
if __name__=="__main__":main()
