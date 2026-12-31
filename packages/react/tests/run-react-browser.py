#!/usr/bin/env python3
"""Actual isolated React development lifecycle and accepted guarded DOM/SDK."""
import argparse, hashlib, importlib.metadata, json, os, re, shutil, subprocess, threading
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
BASE="52f0216ccf8c46ad9237d6f0aabe75211a79a619"
TREE="e01869b6e696dbd3450964f7030f5f60b03bf817"
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
NAMES={"@types/react","@types/react-dom","csstype","react","react-dom","scheduler"}
DEPS={"react":"19.3.1","react-dom":"19.3.1"}
DEV={"@types/react":"19.3.4","@types/react-dom":"19.3.0"}
class Refusal(ValueError):pass
def require(ok,reason):
    if not ok:raise Refusal(reason)
def pin(raw):return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}
def read(path,max_bytes=16*1024*1024):
    require(path.is_file() and not path.is_symlink() and path.stat().st_size<=max_bytes,"file-role")
    return path.read_bytes()
def digest(path):
    h=hashlib.sha256();size=0
    with path.open("rb") as f:
        while b:=f.read(1024*1024):h.update(b);size+=len(b)
    return {"bytes":size,"sha256":h.hexdigest()}
def encode(data):return (json.dumps(data,indent=2,sort_keys=True)+"\n").encode()
def write(path,value):path.write_bytes(encode(value))
def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT,timeout=30)
def source_state(bank):
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    require(git("rev-parse",BASE+"^{tree}").decode().strip()==TREE and
            subprocess.run(["git","merge-base","--is-ancestor",BASE,"HEAD"],cwd=ROOT).returncode==0,
            "accepted-base")
    require(all(n.startswith("packages/react/") for n in git("diff","--name-only",BASE,"HEAD").decode().splitlines()),"non-react-delta")
    pins={}
    for n,v in bank["acceptedSource"]["sourcePins"].items():
        raw=read(ROOT/n);require(pin(raw)==v and git("show",BASE+":"+n)==raw,"accepted-source-drift:"+n);pins[n]=v
    mirror_paths=git("ls-tree","-r","--name-only",BASE,"packages/sdk/src","packages/dom/src/mount.ts").decode().splitlines()
    for n in git("ls-files","packages/react/src","packages/react/tests").decode().splitlines():
        if "/evidence/" not in n:
            pins[n]=pin(read(ROOT/n))
            if n.endswith((".tsx",".ts",".json",".html")):mirror_paths.append(n)
    for n in mirror_paths:pins[n]=pin(read(ROOT/n))
    return {"revision":git("rev-parse","HEAD").decode().strip(),"tree":git("rev-parse","HEAD^{tree}").decode().strip(),
            "pins":pins,"mirrorPaths":sorted(set(mirror_paths))}
def run(args,cwd,env,logs,steps,name,expected=0):
    try:
        p=subprocess.run([str(x) for x in args],cwd=cwd,env=env,capture_output=True,timeout=120)
        out,err,rc=p.stdout,p.stderr,p.returncode
    except subprocess.TimeoutExpired as ex:out,err,rc=ex.stdout or b"",ex.stderr or b"",None
    (logs/(name+".stdout")).write_bytes(out);(logs/(name+".stderr")).write_bytes(err)
    steps.append({"id":name,"actualExit":rc,"stdout":pin(out),"stderr":pin(err)})
    require(rc is not None and (rc!=0 if expected is None else rc==expected),name+"-exit:"+str(rc))
    return out,err
def tree(root,allow_links=False):
    result={}
    for p in sorted(root.rglob("*")):
        name=p.relative_to(root).as_posix()
        if p.is_symlink():
            require(allow_links and p.resolve(strict=True).is_relative_to(root.resolve()),"unexpected-link")
            result[name]={"link":os.readlink(p)}
        elif p.is_file():result[name]=pin(read(p))
        else:require(p.is_dir(),"nonregular-tree-role")
        require(len(result)<=10000,"tree-extent")
    return result
def project_lock(raw,meta,accepted):
    require(accepted["lockfileVersion"]==2 and accepted["configVersion"]==1 and NAMES<=set(accepted["packages"]),"accepted-lock")
    head=json.dumps({"lockfileVersion":2,"configVersion":1,"workspaces":{"":{k:meta[k] for k in ("name","dependencies","devDependencies")}}},indent=2)
    lines=[head[:-2]+",",'  "packages": {']
    for n in sorted(NAMES):
        prefix="    "+json.dumps(n)+": "
        found=[s for s in raw.decode().splitlines() if s.startswith(prefix)]
        require(len(found)==1 and found[0].endswith(",") and json.loads(found[0][len(prefix):-1])==accepted["packages"][n],"accepted-raw-lock-row")
        lines.append(found[0])
    lines.extend(["  }","}"])
    return ("\n".join(lines)+"\n").encode()
def registry_tree(compiler,cache):
    result={}
    for n in sorted(NAMES):
        aliases=[p for p in (cache/n).iterdir() if p.is_symlink()]
        require(len(aliases)==1,"approved-package-cache-alias")
        ref=tree(aliases[0].resolve(strict=True));actual=(compiler/"node_modules"/n).resolve(strict=True)
        require(actual.is_relative_to(compiler.resolve()) and tree(actual)==ref and ref,"installed-registry-role-drift")
        result[n]={"files":len(ref),"inventory":pin(encode(ref))}
    return result
def prepare(bun,out,env,source,logs,steps):
    compiler=out/"compiler";compiler.mkdir()
    meta={"name":"solace-react001-private-browser-compiler","version":"0.0.0","private":True,
          "type":"module","dependencies":DEPS,"devDependencies":DEV}
    write(compiler/"package.json",meta)
    parser='console.log(JSON.stringify(Bun.JSONC.parse(await Bun.file("bun.lock").text())))'
    accepted=json.loads(run([bun,"-e",parser],ROOT,env,logs,steps,"accepted-lock-readback")[0])
    projected=project_lock(read(ROOT/"bun.lock"),meta,accepted)
    (compiler/"bun.lock").write_bytes(projected)
    run([bun,"install","--frozen-lockfile","--offline","--ignore-scripts","--linker=hoisted"],compiler,env,logs,steps,"actual-fixture-frozen-install")
    actual=json.loads(run([bun,"-e",parser],compiler,env,logs,steps,"actual-frozen-lock-readback")[0])
    require(read(compiler/"bun.lock")==projected and set(actual["packages"])==NAMES
            and all(actual["packages"][n]==accepted["packages"][n] for n in NAMES),"external-lock-drift")
    for n in source["mirrorPaths"]:
        raw=read(ROOT/n);require(pin(raw)==source["pins"][n],"source-copy-pin")
        p=compiler/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(raw)
    physical=registry_tree(compiler,Path(env["BUN_INSTALL_CACHE_DIR"]))
    return compiler,{"projectedLock":pin(projected),"fixtureManifest":pin(read(compiler/"package.json")),
        "registryTrees":physical,"registryRows":{n:accepted["packages"][n] for n in sorted(NAMES)},
        "origin":"Exact six accepted registry raw rows + external fixture workspace row; actual frozen local install, no new resolution or source alias."}
def after(compiler,identity,source,env):
    require(pin(read(compiler/"package.json"))==identity["fixtureManifest"]
            and pin(read(compiler/"bun.lock"))==identity["projectedLock"]
            and registry_tree(compiler,Path(env["BUN_INSTALL_CACHE_DIR"]))==identity["registryTrees"],"compiler-install-or-lock-drift")
    for n in source["mirrorPaths"]:require(pin(read(compiler/n))==source["pins"][n] and read(compiler/n)==read(ROOT/n),"mirror-source-drift")
def audit_graph(meta,compiler,source):
    inputs=meta["inputs"];outputs=meta["outputs"]
    permitted={n for n in source["mirrorPaths"] if n.endswith((".ts",".tsx"))}
    vendor=("node_modules/react/","node_modules/react-dom/","node_modules/scheduler/")
    require("packages/react/src/editor-surface.tsx" in inputs and "packages/dom/src/mount.ts" in inputs
            and "packages/sdk/src/session.ts" in inputs and "packages/sdk/src/changes.ts" in inputs
            and all(n in permitted or n.startswith(vendor) for n in inputs),"unexpected-browser-graph")
    require(any("react.development.js" in n for n in inputs) and
            any("react-dom-client.development.js" in n for n in inputs),"not-actual-react-development-build")
    require(len(outputs)==1 and not next(iter(outputs.values()))["imports"],"browser-output-imports")
    for n in inputs:require(read(compiler/n),"actual-graph-input")
    return {"inputs":sorted(inputs),"inputCount":len(inputs),
            "actualReactDevelopment":True,"outputImports":0}


LABELS={"A":"Local A","B":"Local B","C":"Local C","D":"Local D"}
def context_snapshot_validate(actual,step,bank):
    bindings=actual["bindings"]
    for key,count in step["captures"].items():require(bindings[key]["captures"]==count,"capture-count:"+step["id"]+":"+key)
    for key,count in step["invokes"].items():require(bindings[key]["calls"]==count,"invoke-count:"+step["id"]+":"+key)
    require(actual["peakConnectedNative"]<=1,"overlap-native-owned-surfaces")
    for row in actual["nativeRows"]:
        expected=1 if row["connected"] else 0
        require(row["adds"]==5 and row["removes"]==(0 if row["connected"] else 5)
                and set(row["listenerCounts"].values())=={expected},"native-listener-retention")
    for key,p in bindings.items():
        literal=bank["ports"][key]
        expected=[x for x in literal["states"] if x["revision"]==p["revision"]]
        require(len(expected)==1 and p["text"]==expected[0]["text"],"literal-port-identity")
        require(p["subscribes"]==1 and (p["detaches"],p["releases"],p["listenerActive"])==
                ((1,1,False) if step["id"]=="final-owner-dispose" else (0,0,True)),"caller-session-binding-lifetime")
        require([x["command"] for x in p["commands"]]==literal["exactCommands"][:p["calls"]]
                and all(x["context"]==x["command"]["context"] for x in p["commands"]),"actual-exact-command-recording")
    owned=sum(root["ownedCount"] for root in actual["roots"].values())
    if step["ownedSurfaceCount"]=="<=1":require(owned<=1,"pending-owned-count")
    else:require(owned==step["ownedSurfaceCount"],"owned-count:"+step["id"])
    if step["readyNotifications"] is not None:
        scoped={"A","B"} if step["activePort"] in {"A","B"} else {"C","D"}
        require(sum(x["key"] in scoped for x in actual["readiness"])==step["readyNotifications"],"ready-callback-count:"+step["id"])
    expected_context=step["activeContext"]
    if expected_context is not None:
        key=step["activePort"];port=bindings[key]
        roots=[r["surface"] for r in actual["roots"].values() if r["surface"]]
        require(port["lastAdmittedContext"]==expected_context and len(roots)==1 and roots[0]["text"]==port["text"]
                and roots[0]["role"]=="textbox" and roots[0]["connected"],"current-visible-admitted-context:"+step["id"])
    elif owned:
        require(all(not r["surface"]["editable"] for r in actual["roots"].values() if r["surface"]),"pending-native-editable")


def browser_run(browser,artifact,html,bank,out,receipt):
    assets={"/fixture.html":(html,"text/html"),"/fixture.js":(artifact,"text/javascript")}
    served=[]
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path not in assets:self.send_response(404);self.end_headers();return
            raw,mime=assets[self.path];served.append({"path":self.path,**pin(raw)})
            self.send_response(200);self.send_header("Content-Type",mime)
            self.send_header("Content-Length",str(len(raw)));self.send_header("Cache-Control","no-store")
            self.end_headers();self.wfile.write(raw)
        def log_message(self,*args):pass
    server=ThreadingHTTPServer(("127.0.0.1",0),Handler)
    worker=threading.Thread(target=server.serve_forever,daemon=True);worker.start()
    origin="http://127.0.0.1:"+str(server.server_port)
    paths=[];errors=[];console=[]
    def new_page():
        context=browser.new_context(viewport={"width":760,"height":420},service_workers="block")
        page=context.new_page()
        page.on("request",lambda e:paths.append(e.url))
        page.on("pageerror",lambda e:errors.append(str(e)[:300]))
        page.on("console",lambda e:console.append({"type":e.type,"text":e.text[:400]}))
        page.route("**/*",lambda route:route.continue_() if route.request.url in {origin+x for x in assets} else route.abort())
        page.goto(origin+"/fixture.html")
        page.wait_for_function("typeof window.reactFixture==='object'")
        page.evaluate("bank => window.reactFixture.initialize(bank)",bank)
        return context,page
    def call(page,method,args=()):
        return page.evaluate("([m,a])=>window.reactFixture[m](...a)",[method,list(args)])
    def settle(page):
        # One actual owner-document task after the already executed action
        # lets pending microtasks settle. Read actual gated conditions; no
        # timer substitutes for readiness or a performance measurement.
        page.evaluate("new Promise(r=>setTimeout(r,0))")
    def ready(page,slot,key,text):
        page.wait_for_function("arg=>{const s=window.reactFixture.snapshot(); const n=s.roots[arg[0]].surface;return !!n && n.text===arg[2] && s.bindings[arg[1]].sessionState==='ready' && s.readiness.some(x=>x.slot===arg[0] && x.key===arg[1]);}",arg=[slot,key,text])
        settle(page)
    contexts=[]
    try:
        # Separate actual diagnostic control: the naïve direct effect has
        # no retired settlement handoff, using the same checked authority.
        ctx,page=new_page();contexts.append(ctx)
        call(page,"naiveMount");settle(page)
        before=call(page,"snapshot")
        require(before["bindings"]["A"]["captures"]==1 and before["naiveFailures"]==["baseline-refused"],
                "naive-strict-overlap-contrast")
        call(page,"release",("A",))
        page.wait_for_function("window.reactFixture.snapshot().bindings.A.sessionState==='ready'")
        settle(page)
        failed=call(page,"snapshot")
        require(sorted(failed["naiveFailures"])==["baseline-refused","detached"]
                and failed["roots"]["main"]["surface"]["editable"] is False
                and failed["roots"]["main"]["surface"]["text"]==""
                and failed["bindings"]["A"]["calls"]==0,"naive-actual-no-ready")
        final=call(page,"finish")
        receipt["actualNaiveControl"]={"status":"Expected Fail of direct effect without retired handoff",
            "beforeRelease":before,"afterRelease":failed,"explicitCallerFinish":final}
        ctx.close();contexts.remove(ctx)
        # Actual positive trace, fresh React root and four fresh caller
        # sessions; no state/authority reused from the diagnostic control.
        ctx,page=new_page();contexts.append(ctx)
        stages=[];receipt["observations"]=stages
        old_a=None;permission_id=None
        for step in bank["steps"]:
            ident=step["id"];control=None
            if ident=="strict-pending":call(page,"mount",("main","A",LABELS["A"]))
            elif ident=="pending-switch-b":call(page,"change",("main","B",LABELS["B"],True));ready(page,"main","B","sun")
            elif ident=="pending-return-a":call(page,"change",("main","A",LABELS["A"],True))
            elif ident=="strict-settle-a":call(page,"release",("A",));ready(page,"main","A","Aé")
            elif ident in {"edit-a","edit-a-plus","edit-b"}:
                key="B" if ident=="edit-b" else "A";text="sun?" if key=="B" else "Aé!+" if ident=="edit-a-plus" else "Aé!"
                data="?" if key=="B" else "+" if ident=="edit-a-plus" else "!"
                call(page,"caret",("main",));page.keyboard.insert_text(data)
                ready(page,"main",key,text)
            elif ident=="permission-off":
                permission_id=call(page,"snapshot")["roots"]["main"]["surface"]["id"]
                call(page,"change",("main","A",LABELS["A"],False))
                page.keyboard.insert_text("x")
            elif ident=="permission-on":call(page,"change",("main","A",LABELS["A"],True))
            elif ident=="label-remount":
                old_a=call(page,"snapshot")["roots"]["main"]["surface"]["id"]
                call(page,"change",("main","A","Local A revised",True));ready(page,"main","A","Aé!")
            elif ident=="stale-old-event":
                control=call(page,"oldInput",(old_a,))
                require(control=={"connected":False,"dispatch":True,"prevented":False,"trusted":False},"stale-old-native-listener")
            elif ident=="switch-b":call(page,"change",("main","B",LABELS["B"],True));ready(page,"main","B","sun")
            elif ident=="duplicate-boundary":
                call(page,"mount",("duplicate","B","Duplicate B",True,False))
                control=call(page,"duplicateRoot",("main","A"))
                require(control=="root-in-use","duplicate-root-not-refused")
                call(page,"unmount",("duplicate",))
            elif ident=="normal-unmount":call(page,"unmount",("main",))
            elif ident=="pending-c":call(page,"mount",("main","C",LABELS["C"],True,False))
            elif ident=="pending-c-unmount":call(page,"unmount",("main",))
            elif ident=="pending-c-remount":call(page,"mount",("replacement","C",LABELS["C"],True,True))
            elif ident=="pending-c-settle":call(page,"release",("C",));ready(page,"replacement","C","Aé")
            elif ident=="c-normal-unmount":call(page,"unmount",("replacement",))
            elif ident=="pending-d":call(page,"mount",("main","D",LABELS["D"],True,False))
            elif ident=="pending-d-unmount":call(page,"unmount",("main",))
            elif ident=="pending-d-release":
                call(page,"release",("D",))
                page.wait_for_function("window.reactFixture.snapshot().bindings.D.sessionState==='ready'")
            elif ident=="final-owner-dispose":call(page,"finish")
            else:raise Refusal("unknown-original-stage:"+ident)
            settle(page)
            actual=call(page,"snapshot")
            stages.append({"id":ident,"actual":actual,**({"actualControl":control} if control is not None else {})})
            context_snapshot_validate(actual,step,bank)
            require(page.locator("#unrelated").inner_text()=="Synthetic outside host sentinel","unrelated-host-mutated")
            if ident=="strict-pending":
                require(actual["probe"]==[{"slot":"main","event":"setup"},{"slot":"main","event":"cleanup"},{"slot":"main","event":"setup"}],"actual-development-strictmode-probe")
            if ident in {"permission-off","permission-on"}:
                surface=actual["roots"]["main"]["surface"]
                require(surface["id"]==permission_id and surface["editable"]==(ident=="permission-on"),"permission-remounted-or-unapplied")
            if ident=="label-remount":
                surface=actual["roots"]["main"]["surface"]
                require(surface["id"]!=old_a and surface["label"]=="Local A revised","label-remount-identity")
            if ident=="duplicate-boundary":
                require(actual["errors"]==[{"slot":"duplicate","code":"session-in-use"}],"duplicate-native-owner-refusal")
            if ident=="edit-a":
                require(actual["roots"]["main"]["surface"]["selectedUnit"]==3,"actual-native-caret-a")
                page.screenshot(path=str(out/"edit-a.png"))
            if ident=="edit-a-plus":require(actual["roots"]["main"]["surface"]["selectedUnit"]==4,"actual-native-caret-a-plus")
            if ident=="edit-b":
                require(actual["roots"]["main"]["surface"]["selectedUnit"]==4,"actual-native-caret-b")
                page.screenshot(path=str(out/"edit-b.png"))
        last=stages[-1]["actual"]
        require([x["key"] for x in last["readiness"]]==["B","A","A","B","C"]
                and last["errors"]==[{"slot":"duplicate","code":"session-in-use"}],"stale-callback-or-duplicate-ready")
        accepted=[e for e in last["events"] if e["trusted"] and e["data"] in {"!","+","?"}]
        require([e["data"] for e in accepted]==["!","+","?"] and all(e["prevented"] and e["ranges"]==1
                and e["inputType"]=="insertText" for e in accepted),"actual-native-input-recording")
        receipt["screenshots"]={name:pin(read(out/name)) for name in ("edit-a.png","edit-b.png")}
        # React dev may announce DevTools as information; disclose every
        # actual message and never allow errors, warnings or arbitrary logs.
        require(not errors and all(x["type"]=="info" and "React DevTools" in x["text"] for x in console)
                and all(p in {origin+x for x in assets} for p in paths),"local-browser-runtime-clean")
    finally:
        receipt["localRequests"]=[p[len(origin):] if p.startswith(origin) else "unexpected-external" for p in paths]
        receipt["served"]=served;receipt["pageErrors"]=errors;receipt["console"]=console
        for c in contexts:c.close()
        server.shutdown();server.server_close();worker.join(timeout=5)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bun-executable",type=Path,required=True)
    p.add_argument("--browser-executable",type=Path,required=True)
    p.add_argument("--cache-dir",type=Path,required=True)
    p.add_argument("--receipt-dir",type=Path,required=True)
    p.add_argument("--expect-missing-adapter",action="store_true")
    args=p.parse_args();out=args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-receipt-dir")
    out.mkdir();logs=out/"logs";logs.mkdir()
    receipt={"schema":"solace.react001-private-lifecycle.v1","actualStatus":"Not run",
        "scope":"Original synthetic actual React development browser fixture, source-only lifecycle; no installed adapter, Rust authority, shared manifest, UI/renderer or product support.",
        "browserExecuted":False,"steps":[]}
    status=4
    try:
        require(__debug__,"optimized-python-refused")
        bun=args.bun_executable.resolve(strict=True);browser=args.browser_executable.resolve(strict=True);cache=args.cache_dir.resolve(strict=True)
        require(digest(bun)["sha256"]==BUN_SHA,"wrong-bun")
        require(digest(browser)["sha256"]==BROWSER_SHA,"wrong-browser")
        require(importlib.metadata.version("playwright")=="1.62.0","wrong-playwright")
        initial=tree(cache,True);require(len(initial)==2822,"approved-cache-inventory")
        home=out/"home";home.mkdir();local=home/"cache"
        shutil.copytree(cache,local,symlinks=True);require(tree(local,True)==initial,"cache-copy")
        env={"HOME":str(home),"PATH":str(bun.parent)+":/usr/bin:/bin","BUN_INSTALL_CACHE_DIR":str(local),
             "LANG":"C.UTF-8","LC_ALL":"C.UTF-8","TZ":"UTC","NODE_ENV":"development"}
        steps=receipt["steps"]
        revision,_=run([bun,"--revision"],ROOT,env,logs,steps,"bun-revision")
        require(revision.decode().strip()=="1.5.0+9749a871a","wrong-bun-version")
        bank=json.loads(read(HERE/"expectations-v1.json"));source=source_state(bank)
        receipt.update(source=source,bank=pin(read(HERE/"expectations-v1.json")),
                       bunExecutableSha256=BUN_SHA,browserExecutableSha256=BROWSER_SHA,
                       cache={"entries":len(initial),"inventory":pin(encode(initial))})
        status=1
        compiler,identity=prepare(bun,out,env,source,logs,steps);receipt["compiler"]=identity
        if args.expect_missing_adapter:
            require(not (ROOT/"packages/react/src/editor-surface.tsx").exists(),"red-requires-missing-adapter")
            red_out,red_err=run([bun,"check","--no-script","-p","packages/react/tests/tsconfig.json"],
                compiler,env,logs,steps,"missing-adapter-strict-red",None)
            require(b"TS2307" in red_out+red_err and b"editor-surface" in red_out+red_err,"wrong-red-diagnostic")
            receipt.update(actualStatus="Fail",failure="missing-adapter-strict-red")
        else:
            run([bun,"check","--no-script","-p","packages/react/tests/tsconfig.json"],compiler,env,logs,steps,"actual-react-strict")
            refused_stdout,refused_stderr=run([bun,"check","--no-script","-p","packages/react/tests/tsconfig.negative.json"],
                compiler,env,logs,steps,"actual-react-type-boundary-refusals",None)
            diagnostics=re.findall(rb"types-negative\.tsx\((\d+),\d+\): error TS(\d+):",refused_stdout+refused_stderr)
            require({int(n) for n,_ in diagnostics}=={3,4,5},"react-typed-boundary-refusal")
            receipt["typedRefusalDiagnostics"]=[[int(n),int(code)] for n,code in diagnostics]
            run([bun,"build","packages/react/tests/react-lifecycle-fixture.tsx","--target=browser","--format=esm",
                '--define=process.env.NODE_ENV:"development"',"--outfile="+str(out/"fixture.js"),
                "--metafile="+str(out/"metafile.json")],compiler,env,logs,steps,"actual-development-browser-build")
            module=read(out/"fixture.js");meta=read(out/"metafile.json")
            receipt["artifact"]={"code":pin(module),"metafile":pin(meta),"graph":audit_graph(json.loads(meta),compiler,source)}
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                b=pw.chromium.launch(headless=True,executable_path=str(browser),chromium_sandbox=True,args=["--enable-automation"])
                try:
                    argv=b.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(b.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),"browser-sandbox")
                    receipt.update(browserExecuted=True,browserVersion=b.version,sandboxActualArgsVerified=True)
                    browser_run(b,module,read(HERE/"fixture.html"),bank,out,receipt)
                finally:b.close()
            receipt["actualStatus"]="Pass";status=0
        after(compiler,identity,source,env)
        require(source_state(bank)==source and tree(cache,True)==initial,"source-or-shared-cache-drift")
        receipt["sourceAndExternalCacheUnchanged"]=True
    except Exception as e:
        receipt.update(actualStatus="Not run" if status==4 else "Fail",failureType=type(e).__name__,failure=str(e)[:500])
        if status==0:status=1
    write(out/"receipt.json",receipt)
    print(receipt["actualStatus"],receipt.get("failure","actual-private-react-lifecycle"))
    return status
if __name__=="__main__":raise SystemExit(main())
