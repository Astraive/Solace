#!/usr/bin/env python3
"""DOM-004 actual local Chromium over accepted public SDK and original synthetic reader.
The independent expected-only bank is unmodified; actual reader requests,
responses, native points, ownership and model/revision observations are separate.
"""
from __future__ import annotations
import argparse, hashlib, importlib.metadata, json, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parents[3]
HERE=Path(__file__).resolve().parent
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
CHROMIUM_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BANK_SHA="28bc726a62ff8fabd78d349fe794024df2a63471bffbff6fc514af59df87c0aa"
PENDING_SHA="5d19d6373f1efdb7c5614409e505dd439005d16b37f4ebca8ec54660d1473865"
DUPLICATE_SHA="f00cf79f27aa27918d9ff887b8d0a6da94a5d58d60a9faf3620ee361c38e7695"
SDK=("index","session","commands","changes","extensions","selection","effects","document-io")
HTML='<!doctype html><meta charset="utf-8"><title>Original Unicode selection fixture</title><main><section id="selection-root"><span id="decoration">Outside original</span><span id="after">Outside after</span></section><section id="foreign-root"></section></main>'
def pin(raw):return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}
def read(p):return pin(p.read_bytes())
def require(ok,reason):
    if not ok:raise RuntimeError(reason)
def git(*a):return subprocess.check_output(["git",*a],cwd=ROOT).decode().strip()
def source(red):
    names=["packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts","packages/dom/tests/selection-expectations-v1.json","packages/dom/tests/selection-fixture.ts",
           "packages/dom/tests/run-selection-browser.py","packages/dom/tests/tsconfig.selection.json","packages/dom/tests/selection-pending-expectations-v1.json","packages/dom/tests/selection-duplicate-expectations-v1.json","docs/architecture/adr/dom-input-contract.md",
           "docs/architecture/contracts/selection-offsets.md","docs/architecture/document-engine.md",*[f"packages/sdk/src/{n}.ts" for n in SDK],
           "packages/sdk/package.json","packages/sdk/scripts/check-headless.ts","package.json","bun.lock"]
    if not red:names.append("packages/dom/src/selection-map.ts")
    return {"revision":git("rev-parse","HEAD"),"tree":git("rev-parse","HEAD^{tree}"),"status":subprocess.check_output(["git","status","--porcelain","--untracked-files=all"],cwd=ROOT).decode(),"pins":{n:read(ROOT/n) for n in sorted(names)}}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ("bun","browser","receipt-dir"):p.add_argument("--"+n,type=Path,required=True)
    p.add_argument("--unimplemented-red",action="store_true",help="Only actual missing-source build refusal; never accepted browser execution.")
    args=p.parse_args();out=args.receipt_dir.resolve();require(not out.exists() and ROOT not in out.parents,"fresh-external-receipt");out.mkdir()
    result={"schema":"solace.dom004-selection-browser-v1","scope":"Actual Chromium and accepted public checked SDK over original finite injected selection reader; no actual Rust/WASM read authority or general editor/platform claim.","status":"Not run","browserExecuted":False,"developerUnimplementedRed":args.unimplemented_red,"stages":[]};error=None
    try:
        require(__debug__,"optimized-python-refused")
        if args.unimplemented_red:require(not (ROOT/"packages/dom/src/selection-map.ts").exists(),"unimplemented-source-must-be-absent")
        before=source(args.unimplemented_red);result["source"]=before
        bun=args.bun.resolve(strict=True);browser=args.browser.resolve(strict=True)
        require(read(bun)["sha256"]==BUN_SHA and read(browser)["sha256"]==CHROMIUM_SHA,"reviewed-tool-pin")
        require(subprocess.check_output([str(bun),"--revision"]).decode().strip()=="1.5.0+9749a871a" and importlib.metadata.version("playwright")=="1.62.0","reviewed-tools")
        raw=(HERE/"selection-expectations-v1.json").read_bytes();bank=json.loads(raw);require(pin(raw)["sha256"]==BANK_SHA and bank["status"]=="Not run","original-independent-expected-only-bank")
        result["fixture"]=pin(raw)
        extra_raw=(HERE/"selection-pending-expectations-v1.json").read_bytes();duplicate_raw=(HERE/"selection-duplicate-expectations-v1.json").read_bytes()
        extra=json.loads(extra_raw);duplicate=json.loads(duplicate_raw)
        require(pin(extra_raw)["sha256"]==PENDING_SHA and pin(duplicate_raw)["sha256"]==DUPLICATE_SHA and extra["status"]==duplicate["status"]=="Not run","independent-extra-expected-only-banks")
        result["supplementFixtures"]={"pending":pin(extra_raw),"duplicate":pin(duplicate_raw)};bundle=out/"fixture.mjs";meta=out/"metafile.json"
        built=subprocess.run([str(bun),"build","packages/dom/tests/selection-fixture.ts","--target=browser","--format=esm","--outfile="+str(bundle),"--metafile="+str(meta)],cwd=ROOT,capture_output=True,timeout=60)
        (out/"build.log").write_bytes(built.stdout+built.stderr);result.update(buildExit=built.returncode,buildLog=read(out/"build.log"));require(built.returncode==0,"actual-selection-browser-build")
        graph=json.loads(meta.read_bytes());result.update(bundle=read(bundle),metafile=read(meta));expected={"packages/dom/tests/selection-fixture.ts","packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts","packages/dom/src/selection-map.ts",*[f"packages/sdk/src/{n}.ts" for n in SDK]}
        require(set(graph["inputs"])==expected and len(graph["outputs"])==1 and not next(iter(graph["outputs"].values()))["imports"],"actual-selection-graph-scope")
        result["graph"]={"inputs":sorted(graph["inputs"]),"externalImports":0}
        from playwright.sync_api import sync_playwright
        console=[];errors=[];requests=[]
        with sync_playwright() as pw:
            loaded=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
            try:
                argv=loaded.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(loaded.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),"actual-browser-sandbox")
                result.update(browserExecuted=True,browserVersion=loaded.version,sandboxActualArgsVerified=True,status="Fail")
                ctx=loaded.new_context()
                try:
                    ctx.route("**/*",lambda route:route.abort());page=ctx.new_page();page.on("console",lambda e:console.append(e.type));page.on("pageerror",lambda e:errors.append(str(e)));page.on("request",lambda q:requests.append(q.url))
                    page.set_content(HTML);page.add_script_tag(content=bundle.read_text(),type="module");page.wait_for_function("typeof window.selectionFixture==='object'")
                    f=bank["fixture"];block_by_id={x["id"]:x for x in f["blocks"]};observed_reads=[];expected_commands=[];previous=None;previous_revision=None
                    def current(revision):return {**f["context"],"revision":revision}
                    def normalize_display(a,revision):
                        order=f["expectedBeforePreorder"] if revision=="r0" else f["expectedAfterMovePreorder"]
                        rows=[]
                        for id in order:
                            b=block_by_id[id];children=b["childIds"] if id!="G" or revision=="r0" else f["move"]["expectedTransition"]["GChildren"]
                            rows.append({"id":id,"type":b["type"],"parent":None if id in f["rootChildren"] else "G","text":b["text"],"children":children})
                        require(a["display"]["roots"]==f["rootChildren"] and [{k:x[k] for k in ("id","type","parent","text","children")} for x in a["display"]["rows"]]==rows,"actual-exact-rendered-model-"+revision)
                        ids={x["id"]:(x["wrapperToken"],x["textToken"]) for x in a["display"]["rows"]};tokens=[n for pair in ids.values() for n in pair if n is not None]
                        require(len(ids)==4 and len(tokens)==len(set(tokens))==7,"actual-four-wrappers-three-texts");return ids
                    def native_expected(a,want,ids):
                        for role in ("anchor","focus"):
                            p=a["native"][role];e=want[role];id=e["ownedTextBlockId"]
                            require(p["owner"]=="primary" and p["nodeType"]==3 and p["blockId"]==id and p["token"]==ids[id][1] and p["utf16Offset"]==e["utf16Offset"],"actual-native-"+role)
                        require(a["native"]["collapsed"]==(want["anchor"]==want["focus"]),"native-collapse-preserved")
                    for stage in bank["trace"]:
                        id=stage["id"];w=stage["expected"];revision=stage["currentRevision"]
                        v=page.evaluate("b=>selectionFixture.setup(b)",bank) if id=="ready" else page.evaluate("id=>selectionFixture.runStage(id)",id)
                        result["stages"].append({"id":id,**v});a=v["actual"];ids=normalize_display(a,revision);c=stage["expectedCumulative"]
                        if stage["expectedReaderCallsDelta"]:observed_reads.append({"context":current(revision),"selection":stage["expectedReaderRequest"]})
                        require(a["readerRequests"]==observed_reads and len(a["readerReplies"])==len(observed_reads)==c["readerCalls"],"exact-reader-envelope-and-count-"+id)
                        require(a["primary"]["revision"]==revision and a["primary"]["context"]==current(revision) and a["primary"]["captures"]==c["captures"] and a["primary"]["invokes"]==c["authorityInvokes"],"exact-primary-ledger-"+id)
                        require(a["foreign"]["context"]==f["foreignContext"] and a["foreign"]["invokes"]==0 and a["foreign"]["captures"]==1 and a["foreign"]["commands"]==[],"separate-foreign-owner")
                        require(a["siblings"]==f["otherHostSiblings"] and not a["editable"],"unchanged-host-sentinels-readonly")
                        if id=="ready":
                            require(a["primaryOwned"]==a["foreignOwned"]==1 and a["mountState"]=="ready" and a["mountContext"]==current(revision),"actual-ready-owned-baseline")
                            require(a["mutations"]==[{"type":"childList","target":"$root","oldValue":None,"added":["A","G"],"removed":[]}],"actual-initial-installation")
                        elif id=="authorized-move":
                            m=f["move"];t=m["expectedTransition"];expected_commands.append({"context":current("r0"),"command":{"context":current("r0"),"operations":m["operations"],"selection":m["selection"],"history":m["history"]}})
                            require(v["result"]=={"kind":"changed","baseRevision":"r0","context":current("r1"),"changes":{"rootListChanged":t["rootListChanged"],"affectedIds":t["affectedIds"],"records":[t["record"]],"selection":{"kind":"unrequested"}}},"actual-separately-authorized-checked-move")
                            require(a["mutations"]==[{"type":"childList","target":"G","oldValue":None,"added":[],"removed":["C"]},{"type":"childList","target":"G","oldValue":None,"added":["C"],"removed":[]} ] and ids==previous,"actual-local-move-identities")
                        elif id=="async-stale":
                            require(v["result"]["kind"]=="stale-read-refused" and v["oldTextDetached"] and v["completionNative"]==a["native"] and previous_revision==revision,"actual-same-revision-stale-read")
                            require(all(ids[k][0]!=previous[k][0] and (ids[k][1] is None or ids[k][1]!=previous[k][1]) for k in ids) and a["mutations"]==[{"type":"childList","target":"$root","oldValue":None,"added":["A","G"],"removed":["A","G"]}],"actual-explicit-recovery-view-replaced")
                        elif id=="dispose":
                            require(v["result"]=={"kind":"local-refused","reason":"disposed"} and v["disposedRead"]=={"kind":"local-refused","reason":"disposed"},"retired-mapper-no-call")
                            require(a["primaryOwned"]==a["foreignOwned"]==0 and a["mountState"]=="disposed" and a["mountContext"] is None,"actual-disposal-owned-child")
                            for name in ("primary","foreign"):
                                require(v["beforeCaller"][name]["detaches"]==v["beforeCaller"][name]["releases"]==0 and a[name]["detaches"]==a[name]["releases"]==1 and a[name]["state"]=="disposed","caller-owns-binding-lifetime")
                        else:
                            require(not a["mutations"] and ids==previous,"selection-never-writes-document-"+id)
                            kind=w["kind"]
                            if kind=="mapped":
                                require(v["result"]=={"kind":"mapped","token":{"context":current(revision),"selection":w["selection"]}},"exact-authority-mapped-vector-"+id)
                                native_expected(a,w["native"],ids)
                                if "tokenRestoreReaderDelta" in w:
                                    require(v["restored"]=={"kind":"restored","context":current(revision),"selection":w["selection"]} and v["beforeRestore"]!=a["native"],"actual-native-restore-"+id)
                                else:require(v["restored"] is None,"explicit-held-token-no-restore")
                            else:
                                expect_kind="local-refused" if kind=="local-refused-if-exact-native-offset-observed" else kind
                                require(v["result"]["kind"]==expect_kind and v["beforeNative"]==a["native"] and v["restored"] is None,"actual-refusal-no-selection-write-"+id)
                                if kind=="authority-refused":require(v["result"]=={"kind":"authority-refused","diagnostic":w["diagnostic"]},"actual-canonical-refusal")
                                if id in ("reverse-invalid-midbyte","native-mid-surrogate"):require(v["result"]["reason"]=="not-scalar-boundary","scalar-interior-refusal")
                                if id=="native-mid-surrogate":
                                    result["actualNativeMidSurrogate"]={"status":"Pass" if v["nativeMidSurrogateObserved"] else "Not run","rawEndpointFallback":not v["nativeMidSurrogateObserved"]}
                                    if v["nativeMidSurrogateObserved"]:require(v["beforeNative"]["anchor"]["blockId"]=="Z" and v["beforeNative"]["anchor"]["utf16Offset"]==2,"actual-retained-native-mid-surrogate")
                                if id=="malformed-adjusted":require(v["result"]["reason"]=="unexpected-adjustment" and a["readerReplies"][-1]["selection"]["endpoint"]["adjusted"],"actual-adjusted-reply-refused")
                                if id=="malformed-mechanical-numbers":require(v["result"]["reason"]=="mechanical-coordinate-mismatch" and a["readerReplies"][-1]["selection"]["endpoint"]["utf16CodeUnit"]==5,"actual-inconsistent-reply-refused")
                                if id in ("stale-old-token","reverse-stale-context","same-revision-old-token"):require(v["result"]["reason"]=="stale-revision-or-view","actual-stale-token-or-context")
                                if id in ("detached-text","same-revision-old-raw-node"):require(v["result"]["reason"]=="not-owned-text","actual-detached-node-refused")
                                if id=="cross-owner":require(v["beforeNative"]["anchor"]["owner"]=="primary" and v["beforeNative"]["focus"]["owner"]=="foreign","actual-cross-owner-range")
                                if id=="foreign-owner":require(v["beforeNative"]["anchor"]["owner"]=="foreign","actual-foreign-owner-range")
                                if id=="foreign-decoration":require(v["beforeNative"]["anchor"]["owner"]=="outside","actual-unowned-decoration")
                                if id in ("group-point","paragraph-element"):require(v["beforeNative"]["anchor"]["nodeType"]==1,"actual-element-not-text")
                        require(a["primary"]["commands"]==expected_commands,"exact-actual-command-envelopes-"+id)
                        if id!="dispose":require(a["mountState"]=="ready" and a["mountContext"]==current(revision) and a["primaryOwned"]==a["foreignOwned"]==1 and a["primary"]["detaches"]==a["primary"]["releases"]==a["foreign"]["detaches"]==a["foreign"]["releases"]==0,"live-ownership-"+id)
                        previous=ids;previous_revision=revision
                    # A fresh page and distinct recording owner; no primary rows,
                    # reader counters or expected bank are changed by this contrast.
                    page.close();page=ctx.new_page();page.on("console",lambda e:console.append(e.type));page.on("pageerror",lambda e:errors.append(str(e)));page.on("request",lambda q:requests.append(q.url))
                    page.set_content(HTML);page.add_script_tag(content=bundle.read_text(),type="module");page.wait_for_function("typeof window.selectionFixture==='object'")
                    result["supplementStages"]=[];context=extra["fixture"]["context"];requests_expected=[];replies_expected=[];previous_rows=None
                    stages=extra["trace"][:-1]+[duplicate["control"],extra["trace"][-1]]
                    def supp_point(a,id,offset):
                        t=next(x["textToken"] for x in a["rows"] if x["id"]==id)
                        require(a["native"]["collapsed"] and a["native"]["anchor"]==a["native"]["focus"]=={"id":id,"token":t,"utf16Offset":offset,"owned":True},"actual-supplement-native-point-"+id)
                    for row in stages:
                        id=row["id"];v=page.evaluate("arg=>selectionFixture.setupSupplement(arg[0],arg[1])",[bank,extra]) if id=="native-ready" else page.evaluate("id=>selectionFixture.runSupplement(id)",id)
                        result["supplementStages"].append({"id":id,**v});a=v["actual"]
                        require(a["ledger"]["revision"]==context["revision"] and a["ledger"]["context"]==context and a["ledger"]["captures"]==1 and a["ledger"]["invokes"]==0 and a["ledger"]["subscribes"]==1 and a["ledger"]["commands"]==[],"actual-supplement-same-revision-no-document-operation-"+id)
                        if id=="defer-native-A":
                            mapped=next(x["readerSettles"] for x in extra["trace"] if x["id"]=="native-changed-while-pending")
                            requests_expected.append({"context":context,"selection":row["expectedReaderRequest"]});replies_expected.append({"kind":"read","context":context,"selection":mapped,"activeMarks":[],"availability":{"undo":False,"redo":False}})
                            require(not v["pendingSettled"] and v["result"] is None,"actual-pending-reader-entered-not-settled");supp_point(a,"A",3)
                        if id=="native-changed-while-pending":
                            require(v["pendingSettled"] and v["result"]=={"kind":"stale-read-refused","reason":"stale-native-position"} and v["beforeNative"]==a["native"],"actual-native-changed-same-revision-stale-refusal");supp_point(a,"C",2)
                        if id=="map-current-C":
                            requests_expected.append({"context":context,"selection":row["expectedReaderRequest"]});replies_expected.append({"kind":"read","context":context,"selection":row["readerResult"],"activeMarks":[],"availability":{"undo":False,"redo":False}})
                            require(v["result"]=={"kind":"mapped","token":{"context":context,"selection":row["readerResult"]}} and v["restored"]=={"kind":"restored","context":context,"selection":row["readerResult"]} and v["beforeRestore"]!=a["native"],"actual-fresh-current-C-token-restore");supp_point(a,"C",2)
                        if id=="forged-token-shape":require(v["result"]=={"kind":"local-refused","reason":"unowned-token"} and v["beforeNative"]==a["native"],"actual-forged-token-refused")
                        if id in ("genuine-token-still-usable","duplicate-current-mapper"):
                            mapped=next(x["readerResult"] for x in extra["trace"] if x["id"]=="map-current-C")
                            require(v["restored"]=={"kind":"restored","context":context,"selection":mapped} and v["beforeNative"]==a["native"],"actual-genuine-token-still-valid");supp_point(a,"C",2)
                        if id=="duplicate-current-mapper":
                            require(v["duplicateCreated"] is False and v["result"]=={"kind":"refused","reason":"already-attached"} and v["beforeDuplicate"]=={"readers":2,"invokes":0,"captures":1,"subscribes":1,"native":a["native"],"context":context},"actual-duplicate-owner-no-call")
                            result["duplicateObserverScope"]="Actual finite duplicate refusal, unchanged caller binding subscription/read/invoke/capture and original token. Claim source checks before observeSelection; no private stream subscriber count introspected."
                        if id=="cleanup":require(v["result"]=={"kind":"local-refused","reason":"disposed"} and v["beforeCaller"]=={"detaches":0,"releases":0} and a["ledger"]["detaches"]==a["ledger"]["releases"]==1 and a["ledger"]["state"]=="disposed" and a["owned"]==0 and a["context"] is None,"actual-supplement-owned-cleanup")
                        else:require(a["context"]==context and a["mountState"]=="ready" and a["owned"]==1 and a["ledger"]["detaches"]==a["ledger"]["releases"]==0,"actual-supplement-owned-current")
                        require(a["requests"]==requests_expected and a["replies"]==replies_expected,"actual-supplement-exact-reader-ledger-"+id)
                        require(a["roots"]==["A","G"] and [{k:x[k] for k in ("id","type","parent","text","children")} for x in a["rows"]]==[{"id":b["id"],"type":b["type"],"parent":None if b["id"] in f["rootChildren"] else "G","text":b["text"],"children":b["childIds"]} for b in f["blocks"]] and a["siblings"]==f["otherHostSiblings"],"actual-supplement-model-and-host-unchanged")
                        if id=="native-ready":require(a["mutations"]==[{"type":"childList","target":"$root"}],"actual-supplement-initial-baseline")
                        else:require(not a["mutations"] and a["rows"]==previous_rows,"actual-supplement-no-render-mutation-or-node-replacement-"+id)
                        previous_rows=a["rows"]
                    result.update(consoleCount=len(console),pageErrorCount=len(errors),requestCount=len(requests));require(not console and not errors and not requests,"local-browser-only")
                finally:ctx.close()
            finally:loaded.close()
        require(source(args.unimplemented_red)==before and not args.unimplemented_red,"current-source-admission");result["sourceUnchanged"]=True;result["status"]="Pass"
    except Exception as exc:error=str(exc);result["failureCode"]=error
    finally:(out/"receipt.json").write_text(json.dumps(result,indent=2,sort_keys=True,ensure_ascii=False)+"\n")
    print("DOM-004 browser "+result["status"])
    if result["status"]!="Pass":print(error);raise SystemExit(1 if result["browserExecuted"] else 4)
if __name__=="__main__":main()
