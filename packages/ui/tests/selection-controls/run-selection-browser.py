"""Actual original synthetic standalone UI-007 browser witness."""
from argparse import ArgumentParser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
UI = HERE.parents[1]
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
LOCK_SHA = "2096a41173fc20fb06d95ad0f93bd9395f64083cf924c82ac18977f74adb8f57"


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def pin(path):
    data = path.read_bytes()
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def source_identity():
    require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-source")
    manifest = json.loads((HERE / "provenance.json").read_text())
    require(manifest["issue"] == 218 and manifest["scope"] == "original-synthetic-ui007-v1", "provenance-scope")
    base = manifest["base"]
    require(git("rev-parse", base["revision"] + "^{tree}") == base["tree"], "accepted-base-tree")
    require(subprocess.run(["git", "merge-base", "--is-ancestor", base["revision"], "HEAD"],
                           cwd=ROOT, check=False).returncode == 0, "accepted-base-ancestor")
    pins = {}
    for item in manifest["inputs"]:
        p = ROOT / item["path"]
        require(p.resolve().is_relative_to(ROOT) and not p.is_symlink() and item["path"] not in pins,
                "source-path")
        require(pin(p) == item["identity"], "source-pin")
        pins[item["path"]] = pin(p)
    pins[(HERE / "provenance.json").relative_to(ROOT).as_posix()] = pin(HERE / "provenance.json")
    require(pin(ROOT / "bun.lock")["sha256"] == LOCK_SHA, "lock")
    return {"revision": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"), "pins": pins}


def installed():
    expected = {
        "@ui-sdk/core": ("0.1.0-beta.26", "059d00c4cb3d031dd931bae3165d056a1f46f1d2f47a7cec7dbc45c5aad6905c"),
        "@ui-sdk/react": ("0.1.0-beta.26", "547b8f1654bd2946dd8923b2d184a91e32106e0aafd251fa4009afb64f4b44d4"),
        "react": ("19.3.1", None), "react-dom": ("19.3.1", None),
    }
    result = {}
    for name, (version, digest) in expected.items():
        p = (UI / "node_modules" / name / "package.json").resolve(strict=True)
        require(p.is_relative_to(ROOT), "installed-path")
        obj = json.loads(p.read_text())
        identity = pin(p)
        require(obj["name"] == name and obj["version"] == version
                and (digest is None or digest == identity["sha256"]), "installed-package")
        result[name] = {"version": version, "manifest": identity}
    react = (UI / "node_modules/@ui-sdk/react").resolve(strict=True)
    docs = {
        "docs/components/toggle.md": "6b2164b0463399e329c2204db339e128fd25fad216498d74657437c0209a4f35",
        "docs/components/checkbox.md": "057c90f6516b2ca90811e9954c3546b9deed2714ddf840b926b81de3e7f71b85",
        "dist/toggle.d.ts": "4bb89901b8061b8d099299c65363017f4b091071fb83bf461e8480e4d17eed3c",
        "dist/checkbox.d.ts": "0569becc009236b80333d8ed248081f4badd39a895c2452f1e40e0f570d69119",
    }
    identities = {name: pin(react / name) for name in docs}
    require(all(identities[name]["sha256"] == sha for name, sha in docs.items()), "installed-docs")
    return {"packages": result, "reviewed": identities}


SNAPSHOT = """ids => {
  function paint(el) { const s=getComputedStyle(el); return {color:s.color, background:s.backgroundColor}; }
  function original(id) { const e=document.getElementById(id); return {...paint(e), style:e.getAttribute('style'), text:e.textContent}; }
  const controls=ids.map(id=>{
    const btn=document.querySelector('#'+id+' .solace-selection-control');
    const cue=btn.querySelector('[data-solace-selection-cue]');
    const s=getComputedStyle(btn), c=getComputedStyle(cue), bounds=cue.getBoundingClientRect();
    return {id, role:btn.getAttribute('role'), pressed:btn.getAttribute('aria-pressed'), checked:btn.getAttribute('aria-checked'),
      disabled:btn.disabled, ariaDisabled:btn.getAttribute('aria-disabled'), type:btn.type,
      state:btn.dataset.solaceSelection, kind:btn.dataset.solaceSelectionKind,
      cue:cue.textContent, cueHidden:cue.getAttribute('aria-hidden'), cuePaint:paint(cue),
      cueVisible:c.display!=='none'&&c.visibility==='visible'&&bounds.width>0&&bounds.height>0,
      paint:paint(btn), border:s.borderTopColor, focus:document.activeElement===btn,
      focusVisible:btn.matches(':focus-visible'), outline:s.outlineStyle, outlineWidth:s.outlineWidth, outlineColor:s.outlineColor,
      forcedAdjust:s.forcedColorAdjust, animation:s.animationName, transition:s.transitionDuration};
  });
  return {controls, theme:document.querySelector('[data-solace-theme]').dataset.solaceTheme,
    themeRoot:[document.documentElement.getAttribute('data-solace-theme'),document.body.getAttribute('data-solace-theme')],
    forced:matchMedia('(forced-colors:active)').matches,reduced:matchMedia('(prefers-reduced-motion:reduce)').matches,
    canvas:getComputedStyle(document.querySelector('main')).backgroundColor,
    authored:original('authored'),outside:original('outside'), ledger:window.selectionFixture.ledger()};
}"""


def settle(page):
    page.evaluate("()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(ok)))")


def luma(rgb):
    values = [int(x)/255 for x in rgb.removeprefix("rgb(").removesuffix(")").split(", ")]
    require(len(values) == 3, "rgb-shape")
    return sum((x/12.92 if x <= .04045 else ((x+.055)/1.055)**2.4)*w
               for x, w in zip(values, (.2126,.7152,.0722), strict=True))


def compare_contrast(a,b):
    high, low=sorted((luma(a), luma(b)),reverse=True)
    return (high+.05)/(low+.05)


def observe(page, expected, states, name, receipt, original=None, neutral=False):
    settle(page)
    rows=expected["controls"]
    actual=page.evaluate(SNAPSHOT,[r["id"] for r in rows])
    receipt["observations"].append({"id":name,"actual":actual})
    require(actual["themeRoot"] == [None,None], "global-theme")
    require(len(actual["controls"]) == len(rows), "control-count")
    for row, control in zip(rows, actual["controls"], strict=True):
        id=row["id"]; state=states[id]; role="button" if row["kind"]=="toggle" else "checkbox"
        require(control["id"]==id and control["kind"]==row["kind"] and control["type"]=="button","control-kind")
        require(control["pressed"]==state if role=="button" else control["checked"]==state,"controlled-state-"+id)
        require(control["checked"] is None if role=="button" else control["pressed"] is None,"role-state-"+id)
        require(control["disabled"]==row["disabled"],"disabled-state-"+id)
        require(control["cue"]==expected["cue"][state] and control["state"]==control["cue"].lower()
                and control["cueHidden"]=="true" and control["cueVisible"],"visible-explicit-cue-"+id)
        loc=page.locator("#"+id).get_by_role(role,name=row["label"],exact=True)
        require(loc.count()==1,"stable-accessible-name-"+id)
        ax=loc.aria_snapshot()
        require(row["label"] in ax and 'text: '+control["cue"] not in ax, "cue-not-separately-named-"+id)
        ax_state = "pressed" if role == "button" else "checked"
        if state == "true":
            require("["+ax_state+"]" in ax, "actual-ax-true-"+id)
        elif state == "mixed":
            require("["+ax_state+"=mixed]" in ax, "actual-ax-mixed-"+id)
        else:
            require("["+ax_state not in ax, "actual-ax-false-"+id)
        require(("[disabled]" in ax) == row["disabled"], "actual-ax-disabled-"+id)
        control["ax"]=ax
        require(control["forcedAdjust"]=="auto" and control["animation"]=="none" and control["transition"]=="0s",
                "preferences-"+id)
        if not actual["forced"] and not neutral:
            contrast=compare_contrast(control["paint"]["color"],control["paint"]["background"])
            require(contrast>=4.5,"text-contrast-"+id)
            control["contrast"]=contrast
    if original:
        for key in ("authored","outside"):
            require(actual[key]["style"]==original[key]["style"] and actual[key]["text"]==original[key]["text"],
                    "authored-immutable")
            if not actual["forced"]:
                require(actual[key]==original[key],"unrelated-color-unchanged")
    return actual


def run(args):
    out=args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-output")
    out.mkdir()
    receipt={"schema":"solace.ui007-selection-controls-browser.v1","actualStatus":"Not run",
             "browserExecuted":False,"scope":"Original synthetic standalone local browser controls; no physical assistive speech, editor commands, device or release qualification",
             "observations":[],"agentCases":{}}
    stage="optimized-python"
    try:
        require(__debug__,"optimized-python-refused")
        stage="source"
        source=source_identity(); receipt["source"]=source
        expected=json.loads((HERE/"expected-v1.json").read_text())
        stage="tools"
        bun,binary=args.bun_executable.resolve(),args.browser_executable.resolve()
        require(bun.is_file() and pin(bun)["sha256"]==BUN_SHA,"bun-identity")
        require(binary.is_file() and pin(binary)["sha256"]==BROWSER_SHA,"browser-identity")
        require(subprocess.check_output([str(bun),"--revision"],text=True).strip()=="1.5.0+9749a871a","bun-revision")
        require(importlib.metadata.version("playwright")=="1.62.0","playwright-version")
        receipt.update({"bunArtifact":pin(bun),"browserArtifact":pin(binary),"playwrightVersion":"1.62.0",
                        "installed":installed(),"expected":pin(HERE/"expected-v1.json")})
        stage="build"
        proc=subprocess.run([str(bun),"build",str(HERE/"fixture.tsx"),"--target=browser","--format=esm","--production",
                             "--outfile",str(out/"fixture.js"),"--metafile="+str(out/"metafile.json")],
                            cwd=UI,env=dict(os.environ,NODE_ENV="production"),capture_output=True,timeout=60)
        (out/"build.log").write_bytes(proc.stdout+proc.stderr)
        receipt.update({"buildExit":proc.returncode,"buildLog":pin(out/"build.log")})
        require(proc.returncode==0,"build")
        receipt.update({"artifact":pin(out/"fixture.js"),"metafile":pin(out/"metafile.json")})
        roles={"/":(HERE/"fixture.html","text/html"),"/theme.css":(UI/"src/theme.css","text/css"),
               "/selection-controls.css":(UI/"src/selection-controls.css","text/css"),"/fixture.js":(out/"fixture.js","text/javascript")}
        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                if self.path not in roles:
                    self.send_error(404); return
                file,mime=roles[self.path]; raw=file.read_bytes()
                self.send_response(200); self.send_header("Content-Type",mime); self.send_header("Content-Length",str(len(raw)))
                self.send_header("Cache-Control","no-store"); self.end_headers(); self.wfile.write(raw)
            def log_message(self,*_): pass
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler)
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        origin="http://127.0.0.1:"+str(server.server_port)
        def local(url): return url==origin or url.startswith(origin+"/")
        requests=[]; errors=[]; console=[]
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                stage="browser-launch"
                browser=pw.chromium.launch(executable_path=str(binary),headless=True,chromium_sandbox=True,
                                           args=["--enable-automation"],timeout=60000)
                try:
                    command=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in v or "--disable-setuid-sandbox" in v for v in command),"sandbox")
                    receipt.update({"actualStatus":"Fail","browserExecuted":True,"browserVersion":browser.version,"sandboxActualArgsVerified":True})
                    ctx=browser.new_context(viewport={"width":900,"height":700},device_scale_factor=1)
                    try:
                        ctx.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort())
                        page=ctx.new_page()
                        page.on("request",lambda item:requests.append(item.url))
                        page.on("pageerror",lambda _:errors.append("pageerror"))
                        page.on("console",lambda item:console.append(item.type) if item.type in ("error","warning") else None)
                        page.goto(origin,wait_until="networkidle")
                        page.wait_for_function("()=>!!window.selectionFixture")
                        states={row["id"]:row["initial"] for row in expected["controls"]}
                        page.evaluate("""() => {
                          const events=[];
                          for(const type of ['pointerdown','pointerup','click','keydown','keyup']){
                            document.addEventListener(type,e=>{
                              const control=e.target.closest?.('.solace-selection-control');
                              if(control) events.push({type:e.type,id:control.parentElement.id,
                                trusted:e.isTrusted,key:typeof e.key==='string'?e.key:null,
                                detail:typeof e.detail==='number'?e.detail:null});
                            },true);
                          }
                          window.takeSelectionInput=()=>events.splice(0);
                        }""")
                        receipt["actorInputs"]=[]
                        stage="initial"
                        original=observe(page,expected,states,stage,receipt)
                        stage="tab-order"
                        page.locator("#before").focus()
                        visited=["before"]
                        for _ in expected["tabOrder"][1:]:
                            page.keyboard.press("Tab")
                            visited.append(page.evaluate("()=>document.activeElement.closest('[id]')?.id"))
                        receipt["tabOrder"]=visited
                        require(visited==expected["tabOrder"],"tab-order")
                        for row in expected["actions"]:
                            stage=row["id"]; cid=row["control"]; control=page.locator("#"+cid+" .solace-selection-control")
                            before=page.evaluate("()=>selectionFixture.ledger().proposals")
                            page.evaluate("()=>takeSelectionInput()")
                            if row["action"]=="disabled-click":
                                control.scroll_into_view_if_needed()
                                box=control.bounding_box(); require(box is not None,"disabled-visible")
                                page.mouse.click(box["x"]+box["width"]/2,box["y"]+box["height"]/2)
                            elif row["action"]=="click":
                                control.click()
                            else:
                                control.focus(); page.keyboard.press(row["action"])
                            settle(page)
                            after=page.evaluate("()=>selectionFixture.ledger().proposals")
                            delta=[] if row["proposal"] is None else [{"id":cid,"next":row["proposal"],"adopted":row["adopted"]}]
                            events=page.evaluate("()=>takeSelectionInput()")
                            receipt["actorInputs"].append({"id":stage,"action":row["action"],"actual":events,
                                                          "proposals":after[len(before):]})
                            require(all(e["trusted"] and e["id"]==cid for e in events),"trusted-input")
                            if row["action"] in ("click","disabled-click"):
                                require(sum(e["type"]=="pointerdown" for e in events)==1
                                        and sum(e["type"]=="pointerup" for e in events)==1,"pointer-input")
                                if row["action"]=="click":
                                    require(sum(e["type"]=="click" for e in events)==1,"single-pointer-click")
                            else:
                                key=" " if row["action"]=="Space" else row["action"]
                                require([e["key"] for e in events if e["type"] in ("keydown","keyup")]==[key,key],
                                        "keyboard-input")
                            require(after==before+delta,"single-proposal")
                            states[cid]=row["state"]
                            observe(page,expected,states,stage,receipt,original)
                        stage="reset"
                        before=page.evaluate("()=>selectionFixture.ledger().proposals")
                        page.evaluate("()=>selectionFixture.reset()")
                        states={row["id"]:row["initial"] for row in expected["controls"]}
                        actual=observe(page,expected,states,stage,receipt,original)
                        require(actual["ledger"]["proposals"]==before,"host-reset-passive")
                        stage="light-focus"
                        page.locator("#before").focus(); page.keyboard.press("Tab")
                        actual=observe(page,expected,states,stage,receipt,original)
                        first=actual["controls"][0]; require(first["focusVisible"] and first["outlineWidth"]=="2px"
                                                             and compare_contrast(first["outlineColor"],actual["canvas"])>=3,"light-focus")
                        page.screenshot(path=str(out/"light.png"))
                        stage="dark-focus"
                        page.evaluate("()=>selectionFixture.setTheme('dark')"); settle(page)
                        actual=observe(page,expected,states,stage,receipt,original)
                        require(actual["theme"]=="dark","dark-theme")
                        first=actual["controls"][0]; require(first["focusVisible"] and first["outlineWidth"]=="2px"
                                                             and compare_contrast(first["outlineColor"],actual["canvas"])>=3,"dark-focus")
                        page.screenshot(path=str(out/"dark.png"))
                        stage="neutralized-colors"
                        style=page.add_style_tag(content=".solace-selection-control,.solace-selection-control [data-solace-selection-cue]{color:rgb(20,20,20)!important;background:rgb(230,230,230)!important;border-color:rgb(20,20,20)!important;box-shadow:none!important}")
                        actual=observe(page,expected,states,stage,receipt,original,neutral=True)
                        require(len({tuple(x["paint"].values()) for x in actual["controls"]})==1
                                and {x["cue"] for x in actual["controls"]}=={"Off","On","Mixed"},"no-color-dependency")
                        page.screenshot(path=str(out/"neutral.png"))
                        style.evaluate("el=>el.remove()")
                        stage="forced-colors"
                        page.emulate_media(forced_colors="active",reduced_motion="reduce")
                        actual=observe(page,expected,states,stage,receipt,original)
                        require(actual["forced"] and actual["reduced"] and actual["controls"][0]["focusVisible"]
                                and actual["controls"][0]["outlineWidth"]=="2px","forced-focus")
                        page.screenshot(path=str(out/"forced.png"))
                        page.emulate_media(forced_colors="none",reduced_motion="no-preference")
                        for row in expected["agentCases"]:
                            stage="agent-"+row["id"]
                            before=page.evaluate("()=>selectionFixture.ledger().proposals")
                            actual=page.evaluate("id=>selectionFixture.agentCase(id)",row["id"])
                            receipt["agentCases"][row["id"]]=actual
                            settle(page)
                            delta=[] if row["proposal"] is None else [{"id":row["control"],"next":True,"adopted":True}]
                            require(page.evaluate("()=>selectionFixture.ledger().proposals")==before+delta,"agent-proposal")
                            require(actual["result"]["ok"]==(row["proposal"] is not None),"agent-result")
                            if row["proposal"] is not None: states[row["control"]]="true"
                            observe(page,expected,states,stage,receipt,original)
                        stage="final"
                        receipt.update({"allRequestsLocal":all(map(local,requests)),
                                        "requestPaths":[x[len(origin):] for x in requests if local(x)],
                                        "pageErrorCount":len(errors),"consoleCount":len(console),"consoleTypes":console})
                        require(receipt["allRequestsLocal"] and set(receipt["requestPaths"])==set(roles)
                                and len(requests)==len(roles) and not errors and not console,"local-traffic-clean")
                        receipt["screenshots"]={n:pin(out/n) for n in ("light.png","dark.png","neutral.png","forced.png")}
                    finally: ctx.close()
                finally: browser.close()
        finally:
            server.shutdown();server.server_close();thread.join(timeout=5)
        require(source_identity()==source,"source-unchanged")
        receipt.update({"sourceUnchanged":True,"actualStatus":"Pass"})
    except Exception as err:
        receipt["failureStage"]=stage
        receipt["failureClass"]=type(err).__name__
        if isinstance(err,ValueError): receipt["failureCheck"]=str(err)
    (out/"browser-receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print(receipt["actualStatus"],len(receipt["observations"]),receipt.get("failureStage",""))
    return 0 if receipt["actualStatus"]=="Pass" else 1 if receipt["browserExecuted"] else 4


if __name__=="__main__":
    parser=ArgumentParser()
    parser.add_argument("--browser-executable",type=Path,required=True)
    parser.add_argument("--bun-executable",type=Path,required=True)
    parser.add_argument("--receipt-dir",type=Path,required=True)
    raise SystemExit(run(parser.parse_args()))
