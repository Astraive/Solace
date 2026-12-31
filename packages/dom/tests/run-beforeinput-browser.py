#!/usr/bin/env python3
"""Original standalone DOM-006 local Chromium source-fixture qualification.
The injected recording recognizes literal checked SDK commands only, not Rust.
"""
from __future__ import annotations
import argparse, hashlib, importlib.metadata, json, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parents[3]
HERE=Path(__file__).resolve().parent
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
CHROMIUM_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
HTML='<!doctype html><meta charset="utf-8"><title>DOM checked beforeinput local fixture</title><main><section id="beforeinput-root"><span id="before">Before editor</span><span id="after">After editor</span></section></main>'
def pin(raw):return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}
def require(ok,reason):
    if not ok:raise RuntimeError(reason)
def read(path):return pin(path.read_bytes())
def source():
    paths=["packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts","packages/dom/tests/beforeinput-fixture.ts","packages/dom/tests/beforeinput-expectations-v1.json","packages/dom/tests/beforeinput-calibration-v1.json",
           "packages/dom/tests/tsconfig.beforeinput.json","packages/dom/tests/run-beforeinput-browser.py","docs/architecture/adr/dom-input-contract.md",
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
    result={"schema":"solace.dom006-checked-beforeinput-browser-v1","scope":"Original single nonempty unmarked paragraph checked beforeinput, actual local Chromium and injected checked SDK recording only; no actual engine or full editor/package/platform claim.","status":"Not run","browserExecuted":False,"stages":[]}
    error=None
    try:
        require(__debug__,"optimized-python-refused")
        before=source();result["source"]=before
        bun=args.bun.resolve(strict=True);browser=args.browser.resolve(strict=True)
        require(read(bun)["sha256"]==BUN_SHA and read(browser)["sha256"]==CHROMIUM_SHA,"reviewed-tool-pin")
        require(subprocess.check_output([str(bun),"--revision"]).decode().strip()=="1.5.0+9749a871a","reviewed-bun")
        require(importlib.metadata.version("playwright")=="1.62.0","reviewed-playwright")
        f=json.loads((HERE/"beforeinput-expectations-v1.json").read_bytes());result["fixture"]=read(HERE/"beforeinput-expectations-v1.json")
        supplement=json.loads((HERE/"beforeinput-calibration-v1.json").read_bytes());result["calibration"]=read(HERE/"beforeinput-calibration-v1.json")
        require(result["fixture"]==supplement["primaryBank"]=={"bytes":44446,"sha256":"550ea80e7da208126c70381e13c0ade3b3c6c41b1723372a156ef3c21f69ed91"}
            and result["calibration"]=={"bytes":7492,"sha256":"6c7ded5abc024644572c5b0076e6f7770fa2553afa320fc4287722ad0c873189"},"exact-independent-original-banks")
        # The immutable primary desk expectation initially predicted a u4
        # target; prior actual Chromium exposed a different target. Compose
        # only the separately authorized literal replacement and added row.
        primary=f["trace"];replacement=supplement["primaryReplacement"];addition=supplement["additionalContrast"]
        composed=[]
        for row in primary:
            composed.append(replacement["replacement"] if row["id"]==replacement["replaceId"] else row)
            if row["id"]==addition["insertAfterId"]:composed.append(addition["row"])
        require([r["id"] for r in composed]==supplement["expectedCombinedOrder"],"exact-independent-composed-order")
        f["trace"]=composed
        bundle=out/"fixture.mjs";meta=out/"metafile.json"
        built=subprocess.run([str(bun),"build","packages/dom/tests/beforeinput-fixture.ts","--target=browser","--format=esm",
                  "--outfile="+str(bundle),"--metafile="+str(meta)],cwd=ROOT,capture_output=True,timeout=60)
        (out/"build.log").write_bytes(built.stdout+built.stderr);result["buildExit"]=built.returncode
        result["buildLog"]=read(out/"build.log");require(built.returncode==0,"actual-browser-build")
        graph=json.loads(meta.read_bytes());result["bundle"]=read(bundle);result["metafile"]=read(meta)
        expected_inputs={"packages/dom/tests/beforeinput-fixture.ts","packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts",*[f"packages/sdk/src/{name}.ts" for name in ("index","session","commands","changes","extensions","selection","effects","document-io")]}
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
                    page.wait_for_function("typeof window.beforeinputFixture==='object'")
                    def observe(name,value=None):
                        actual=page.evaluate("beforeinputFixture.observe()") if value is None else value
                        result["stages"].append({"id":name,"actual":actual});return actual
                    rows={r["id"]:r for r in f["trace"]};states={r["revision"]:r for r in f["fixture"]["states"]}
                    requests_expected=[];replies_expected=[];commands_expected=[];authorities_expected=[]
                    def assert_stage(row,actual,check_event=True):
                        totals=row["expectedCumulative"];state=states[row["expectedRevision"]]
                        require(actual["captures"]==totals["captures"] and len(actual["readerRequests"])==totals["reads"] and len(actual["commands"])==totals["invokes"] and actual["commits"]==totals["committedCommands"],"actual-counters-"+row["id"])
                        require(actual["readerRequests"]==requests_expected and actual["readerReplies"]==replies_expected and actual["commands"]==commands_expected and actual["authorityReplies"]==authorities_expected,"exact-current-reader-commands-"+row["id"])
                        require(actual["model"]==state["projection"] and actual["text"]==state["text"] and actual["profile"]==f["fixtureId"],"exact-current-model-"+row["id"])
                        require(actual["siblings"]==[f["fixture"]["beforeSibling"],f["fixture"]["afterSibling"]],"host-siblings")
                        if row["id"]!="dispose":
                            require(actual["context"]==state["context"] and actual["state"]=="ready" and actual["editable"] and actual["textIdentity"] and actual["textConnected"] and actual["ownerCount"]==1,"current-owned-text-"+row["id"])
                        expected_event=row.get("beforeinput")
                        if expected_event is not None and check_event:
                            actual_event=actual["events"][-1]
                            if isinstance(expected_event["targetRanges"],str):
                                require(isinstance(actual_event["targetRanges"],list),"actual-unhandled-target-range")
                                expected_event=dict(expected_event,targetRanges=actual_event["targetRanges"])
                            require(actual_event==expected_event,"actual-trusted-native-event-"+row["id"])
                        edits=row["expected"].get("oneAuthoritativeCharacterDataWrite",False)
                        if edits:
                            require(actual["mutations"]==[{"type":"characterData","target":"P","oldValue":states[row["currentRevision"]]["text"],"added":0,"removed":0}],"single-actual-authoritative-character-data-"+row["id"])
                        else:
                            require(not actual["mutations"],"no-native-or-stale-visual-write-"+row["id"])
                        if "caret" in row["expected"]:
                            u=row["expected"]["caret"]["utf16"]
                            require(actual["native"]=={"anchorUtf16":u,"focusUtf16":u,"collapsed":True,"ownedText":"P","activeOwner":True},"actual-authoritative-mapped-caret-"+row["id"])
                    def add_expected(row):
                        reader=row.get("checkedReader")
                        if reader:
                            requests_expected.append(reader["request"]);replies_expected.append(reader.get("reply",reader.get("predeclaredReply")))
                        command=row.get("operation")
                        if command:
                            commands_expected.append({"context":command["context"],"command":command});authorities_expected.append(row["authorityReply"])
                    ready=observe("ready",page.evaluate("f=>beforeinputFixture.begin(f)",f))
                    assert_stage(rows["ready"],ready)
                    for row in (r for r in f["trace"] if "beforeinput" in r):
                        event_expected=row["beforeinput"];src=event_expected["source"];add_expected(row)
                        actual_source=page.evaluate("arg=>beforeinputFixture.prepare(...arg)",[row["id"],src["anchorUtf16"],src["focusUtf16"],row["id"]=="revoke-reenable-dispatch-task"])
                        require(actual_source==src,"actual-native-source-before-"+row["id"])
                        if event_expected["inputType"]=="insertText":page.keyboard.insert_text(event_expected["data"])
                        elif event_expected["inputType"]=="deleteContentBackward":page.keyboard.press("Backspace")
                        elif event_expected["inputType"]=="insertParagraph":page.keyboard.press("Enter")
                        else:raise RuntimeError("fixture-input-type")
                        if row["expectedDelta"]["committedCommands"]:
                            page.wait_for_function("rev=>beforeinputFixture.context()?.revision===rev",arg=row["expectedRevision"],timeout=3000)
                        if row["id"]=="pending-valid-reader":
                            page.wait_for_function("beforeinputFixture.pending()",timeout=3000)
                        page.evaluate("beforeinputFixture.turn()")
                        actual=observe(row["id"]);assert_stage(row,actual)
                        if row["id"] in ("non-egc-refusal","valid-position-reader-declined","definite-current-authority-rejection"):
                            require(actual["native"]==src,"refused-selection-not-overwritten-"+row["id"])
                        if row["id"]=="definite-current-authority-rejection":
                            require(actual["lastOutcome"]==row["authorityReply"],"actual-definite-rejection")
                        if row["id"]=="pending-valid-reader":require(actual["readerPending"],"actual-pending-authority-read")
                    row=rows["external-accepted-delta-during-read"]
                    external=observe(row["id"],page.evaluate("beforeinputFixture.external()"));assert_stage(row,external)
                    row=rows["settle-stale-checked-reader"]
                    stale=observe(row["id"],page.evaluate("beforeinputFixture.settle()"));assert_stage(row,stale)
                    require(not stale["readerPending"] and stale["native"]==external["native"],"actual-stale-read-no-selection-overwrite")
                    finish=observe("dispose",page.evaluate("beforeinputFixture.finish()"))
                    require(finish["state"]=="disposed" and finish["sessionState"]=="disposed" and finish["ownerCount"]==0 and not finish["textConnected"]
                        and finish["detachedText"]==states["r4"]["text"] and finish["captures"]==1 and finish["subscribes"]==1 and finish["detaches"]==1 and finish["releases"]==1
                        and finish["commands"]==commands_expected and finish["readerRequests"]==requests_expected and finish["siblings"]==["Before editor","After editor"],"actual-explicit-lifecycle")
                    result.update(consoleCount=len(events),pageErrorCount=len(errors),requestCount=len(requests))
                    require(not events and not errors and not requests,"local-runtime")
                finally:ctx.close()
            finally:loaded.close()
        require(source()==before,"source-inputs-unchanged");result["sourceUnchanged"]=True;result["status"]="Pass"
    except Exception as exc:
        error=str(exc);result["failureCode"]=error
    finally:(out/"receipt.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("DOM-006 browser "+result["status"])
    if result["status"]!="Pass":print(error);raise SystemExit(1 if result["browserExecuted"] else 4)
if __name__=="__main__":main()
