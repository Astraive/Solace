#!/usr/bin/env python3
"""Original standalone DOM-002 local Chromium source-fixture qualification.
The injected recording recognizes literal checked SDK commands only, not Rust.
"""
from __future__ import annotations
import argparse, hashlib, importlib.metadata, json, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parents[3]
HERE=Path(__file__).resolve().parent
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
CHROMIUM_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
HTML='<!doctype html><meta charset="utf-8"><title>DOM mount local fixture</title><main><section id="a"><span>host A sentinel</span></section><section id="b"><span>host B sentinel</span></section></main>'
def pin(raw):return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}
def require(ok,reason):
    if not ok:raise RuntimeError(reason)
def read(path):return pin(path.read_bytes())
def source():
    paths=["packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts","packages/dom/tests/mount-fixture.ts","packages/dom/tests/mount-expectations-v1.json",
           "packages/dom/tests/tsconfig.json","packages/dom/tests/run-mount-browser.py","docs/architecture/adr/dom-input-contract.md",
           "packages/sdk/src/index.ts","packages/sdk/src/session.ts","packages/sdk/src/commands.ts","packages/sdk/src/changes.ts",
           "packages/sdk/src/extensions.ts","packages/sdk/src/selection.ts","packages/sdk/src/effects.ts","packages/sdk/src/document-io.ts",
           "packages/sdk/package.json","packages/sdk/scripts/check-headless.ts","package.json","bun.lock"]
    return {"revision":subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT).decode().strip(),
            "tree":subprocess.check_output(["git","rev-parse","HEAD^{tree}"],cwd=ROOT).decode().strip(),
            "status":subprocess.check_output(["git","status","--porcelain","--untracked-files=all"],cwd=ROOT).decode(),
            "pins":{path:read(ROOT/path) for path in paths}}
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("bun","browser","receipt-dir"):p.add_argument("--"+name,type=Path,required=True)
    args=p.parse_args();out=args.receipt_dir.resolve();require(not out.exists() and ROOT not in out.parents,"fresh-external-receipt")
    out.mkdir()
    result={"schema":"solace.dom002-standalone-mount-browser-v1","scope":"Original single nonempty unmarked paragraph, actual local Chromium and injected checked SDK recording only; no actual engine or full editor/package/platform claim.","status":"Not run","browserExecuted":False,"stages":[]}
    error=None
    try:
        require(__debug__,"optimized-python-refused")
        before=source();result["source"]=before
        bun=args.bun.resolve(strict=True);browser=args.browser.resolve(strict=True)
        require(read(bun)["sha256"]==BUN_SHA and read(browser)["sha256"]==CHROMIUM_SHA,"reviewed-tool-pin")
        require(subprocess.check_output([str(bun),"--revision"]).decode().strip()=="1.5.0+9749a871a","reviewed-bun")
        require(importlib.metadata.version("playwright")=="1.62.0","reviewed-playwright")
        f=json.loads((HERE/"mount-expectations-v1.json").read_bytes());result["fixture"]=read(HERE/"mount-expectations-v1.json")
        bundle=out/"fixture.mjs";meta=out/"metafile.json"
        built=subprocess.run([str(bun),"build","packages/dom/tests/mount-fixture.ts","--target=browser","--format=esm",
                  "--outfile="+str(bundle),"--metafile="+str(meta)],cwd=ROOT,capture_output=True,timeout=60)
        (out/"build.log").write_bytes(built.stdout+built.stderr);result["buildExit"]=built.returncode
        result["buildLog"]=read(out/"build.log");require(built.returncode==0,"actual-browser-build")
        graph=json.loads(meta.read_bytes());result["bundle"]=read(bundle);result["metafile"]=read(meta)
        expected_inputs={"packages/dom/tests/mount-fixture.ts","packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts",*[f"packages/sdk/src/{name}.ts" for name in ("index","session","commands","changes","extensions","selection","effects","document-io")]}
        require(set(graph["inputs"])==expected_inputs and len(graph["outputs"])==1 and not next(iter(graph["outputs"].values()))["imports"],"actual-graph-scope")
        result["graph"]={"inputs":sorted(graph["inputs"]),"externalImports":0}
        from playwright.sync_api import sync_playwright
        events=[];errors=[];requests=[]
        with sync_playwright() as pw:
            loaded=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
            try:
                argv=loaded.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(loaded.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),"actual-browser-sandbox")
                result.update(browserExecuted=True,browserVersion=loaded.version,sandboxActualArgsVerified=True,status="Fail")
                ctx=loaded.new_context()
                try:
                    ctx.route("**/*",lambda route:route.abort())
                    page=ctx.new_page();page.on("console",lambda e:events.append(e.type));page.on("pageerror",lambda e:errors.append(str(e)));page.on("request",lambda q:requests.append(q.url))
                    page.set_content(HTML);page.add_script_tag(content=bundle.read_text(),type="module")
                    page.wait_for_function("typeof window.mountFixture==='object'")
                    def observe(name,value=None):
                        actual=page.evaluate("mountFixture.read()") if value is None else value
                        result["stages"].append({"id":name,"actual":actual});return actual
                    def assert_commands(row,key,calls):
                        case=f[key]; expected=[]
                        for edit in case["edits"][:calls]:
                            context={"documentId":f["documentId"],"lineageId":case["lineage"],"revision":edit["base"]}
                            command={"context":context,"operations":[{"kind":"replace-text","id":f["blockId"],
                                "startByte":edit["byte"],"endByte":edit["byte"],"text":edit["insert"]}],
                                "selection":{"kind":"caret","endpoint":{"blockId":f["blockId"],
                                "offset":{"unit":"utf16-code-unit","position":edit["unit"]},"affinity":"after"}},
                                "history":{"kind":"command"}}
                            expected.append({"context":context,"command":command})
                        require(row["profile"]=="dom002-original-recording-v1" and row["calls"]==calls
                                and len(expected)==calls and row["commands"]==expected,"actual-recording-commands-"+key+"-"+str(calls))
                    def assert_state(a,b,rev,text,calls,captures,editable=True):
                        row=a[b]
                        require(row["status"]=="ready" and row["context"]["revision"]==rev and row["text"]==text
                                and row["model"]["blocks"][0]["text"]==text and row["calls"]==calls and row["captures"]==captures
                                and row["editable"]==editable and row["surfaceEditable"]==editable and row["rootOwnedCount"]==1
                                and row["sentinel"]=="host "+b.upper()+" sentinel" and row["visibleStable"],"ready-state-"+b+"-"+rev)
                        assert_commands(row,b,calls)
                    pending=observe("pending",page.evaluate("f=>mountFixture.begin(f)",f))
                    require(pending["a"]["status"]=="mounting" and not pending["a"]["editable"] and pending["a"]["calls"]==0,"initial-snapshot-fence")
                    assert_commands(pending["a"],"a",0)
                    assert_state(pending,"b","b0","sun",0,1)
                    ready=observe("ready",page.evaluate("mountFixture.release()"));assert_state(ready,"a","a0","Aé",0,1);assert_state(ready,"b","b0","sun",0,1)
                    result["binding"]={"profile":ready["a"]["profile"],"mode":"injected original deterministic recording through public checked SDK",
                                       "documentId":f["documentId"],"lineages":[ready[key]["context"]["lineageId"] for key in ("a","b")] }
                    require(observe("duplicate",page.evaluate("mountFixture.duplicate()"))==["root-in-use","session-in-use"],"duplicate-root-session")
                    def edit(key,insert,revision):
                        page.evaluate("key=>mountFixture.caret(key)",key)
                        page.keyboard.insert_text(insert)
                        page.wait_for_function("arg=>mountFixture.read()[arg[0]].context?.revision===arg[1]",arg=[key,revision])
                        page.wait_for_function("arg=>mountFixture.read()[arg[0]].selectionUnit===arg[1]",arg=[key,3 if revision=="a1" else 4])
                        actual=observe("edit-"+revision)
                        event=actual["events"][-1]
                        require(event=={"root":key,"type":"beforeinput","trusted":True,"cancelable":True,"prevented":True,"inputType":"insertText","data":insert,"ranges":1},"actual-trusted-route")
                        return actual
                    a=edit("a","!","a1");assert_state(a,"a","a1","Aé!",1,1);assert_state(a,"b","b0","sun",0,1)
                    b=edit("b","?","b1");assert_state(b,"a","a1","Aé!",1,1);assert_state(b,"b","b1","sun?",1,1)
                    page.evaluate("mountFixture.caret('a'); mountFixture.revokeNext()");page.keyboard.insert_text("x")
                    # A genuine owner-window browser task, not just continued microtasks.
                    # A queued proposal that was not cancelled must get its turn before the no-call assertion.
                    page.evaluate("() => new Promise(resolve => document.getElementById('a').ownerDocument.defaultView.setTimeout(resolve, 0))")
                    revoked=observe("revoked");assert_state(revoked,"a","a1","Aé!",1,1,False);assert_state(revoked,"b","b1","sun?",1,1)
                    require(revoked["events"][-1]["prevented"] and revoked["events"][-1]["trusted"],"preentry-revoked-event")
                    # A distinct literal refused gesture. Restoring permission in the same
                    # later native listener must not resurrect its cancelled proposal.
                    page.evaluate("mountFixture.enable('a'); mountFixture.caret('a'); mountFixture.revokeAndEnableNext()")
                    page.keyboard.insert_text("y")
                    page.evaluate("() => new Promise(resolve => document.getElementById('a').ownerDocument.defaultView.setTimeout(resolve, 0))")
                    renewed=observe("revoked-reenabled");assert_state(renewed,"a","a1","Aé!",1,1);assert_state(renewed,"b","b1","sun?",1,1)
                    require(renewed["events"][-1]=={"root":"a","type":"beforeinput","trusted":True,"cancelable":True,"prevented":True,
                                "inputType":"insertText","data":"y","ranges":1},"revoked-reenabled-trusted-no-call")
                    case=page.evaluate("mountFixture.synthetic('a','forged')")
                    require(case=={"dispatch":False,"prevented":True,"trusted":False},"synthetic-owned-refusal");assert_state(observe("synthetic-refused"),"a","a1","Aé!",1,1)
                    page.evaluate("mountFixture.gap()");gap=observe("gap")
                    require(gap["b"]["status"]=="needs-snapshot" and gap["b"]["context"] is None and not gap["b"]["editable"] and gap["b"]["text"]=="sun?" and gap["b"]["model"]["blocks"][0]["text"]=="sun?*","gap-fenced")
                    assert_commands(gap["b"],"b",1)
                    b=observe("recover-b",page.evaluate("mountFixture.recover('b')"));assert_state(b,"b","b3","sun?*",1,2)
                    removed=observe("detach-a",page.evaluate("mountFixture.detachA()"))
                    require(removed["result"]=={"dispatch":True,"prevented":False,"trusted":False} and removed["detached"]["status"]=="detached"
                            and removed["released"]["status"]=="disposed" and removed["released"]["rootOwnedCount"]==0 and removed["released"]["calls"]==1
                            and removed["released"]["sentinel"]=="host A sentinel" and removed["released"]["releases"]==0,"detached-no-stale-edit")
                    assert_commands(removed["detached"],"a",1);assert_commands(removed["released"],"a",1)
                    remount=observe("remount-a",page.evaluate("mountFixture.remount()"))
                    require(remount["stale"]=={"dispatch":True,"prevented":False,"trusted":False},"old-surface-no-listener")
                    assert_state(remount,"a","a1","Aé!",1,1)
                    a=edit("a","+","a2");assert_state(a,"a","a2","Aé!+",2,1);assert_state(a,"b","b3","sun?*",1,2)
                    page.evaluate("mountFixture.dirty()")
                    page.wait_for_function("mountFixture.read().a.status==='needs-snapshot'")
                    dirty=observe("dirty");require(dirty["a"]["status"]=="needs-snapshot" and dirty["a"]["context"] is None and not dirty["a"]["editable"] and dirty["a"]["calls"]==2
                            and dirty["a"]["model"]["blocks"][0]["text"]=="Aé!+","dirty-not-authority")
                    assert_commands(dirty["a"],"a",2)
                    a=observe("recover-a",page.evaluate("mountFixture.recover('a')"));assert_state(a,"a","a2","Aé!+",2,2)
                    finish=observe("finish",page.evaluate("mountFixture.finish()"))
                    for key,count in (("a",2),("b",1)):
                        r=finish[key];require(r["status"]=="disposed" and r["rootOwnedCount"]==0 and r["sentinel"]=="host "+key.upper()+" sentinel"
                            and r["calls"]==count and r["detaches"]==1 and r["releases"]==1 and r["sessionState"]=="disposed","host-lifecycle")
                        assert_commands(r,key,count)
                    result.update(consoleCount=len(events),pageErrorCount=len(errors),requestCount=len(requests))
                    require(not events and not errors and not requests,"local-runtime")
                finally:ctx.close()
            finally:loaded.close()
        require(source()==before,"source-inputs-unchanged");result["sourceUnchanged"]=True;result["status"]="Pass"
    except Exception as exc:
        error=str(exc);result["failureCode"]=error
    finally:(out/"receipt.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("DOM-002 browser "+result["status"])
    if result["status"]!="Pass":print(error);raise SystemExit(1 if result["browserExecuted"] else 4)
if __name__=="__main__":main()
