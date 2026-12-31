#!/usr/bin/env python3
"""DOM-003 local actual Chromium, original injected checked recording only.
The full DOM observation is test-only instrumentation after authority delivery,
never a serialized input to the production incremental reconciliation path.
"""
from __future__ import annotations
import argparse, hashlib, importlib.metadata, json, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parents[3]
HERE=Path(__file__).resolve().parent
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
CHROMIUM_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
SDK=("index","session","commands","changes","extensions","selection","effects","document-io")
HTML='<!doctype html><meta charset="utf-8"><title>Original keyed projection fixture</title><main><section id="keyed-root"><span>host keyed sentinel</span></section></main>'
def pin(raw):return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}
def require(ok,reason):
    if not ok:raise RuntimeError(reason)
def read(p):return pin(p.read_bytes())
def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT).decode().strip()
def source(red):
    paths=["packages/dom/src/mount.ts","packages/dom/tests/keyed-expectations-v1.json","packages/dom/tests/keyed-fixture.ts",
           "packages/dom/tests/run-keyed-browser.py","packages/dom/tests/tsconfig.keyed.json","docs/architecture/adr/dom-input-contract.md",
           *[f"packages/sdk/src/{n}.ts" for n in SDK],"packages/sdk/package.json","packages/sdk/scripts/check-headless.ts","package.json","bun.lock"]
    if not red:paths.extend(("packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts"))
    return {"revision":git("rev-parse","HEAD"),"tree":git("rev-parse","HEAD^{tree}"),"status":subprocess.check_output(["git","status","--porcelain","--untracked-files=all"],cwd=ROOT).decode(),"pins":{n:read(ROOT/n) for n in sorted(paths)}}

def literal_rows(bank,revision,dirty=False):
    s=next(x for x in bank["states"] if x["revision"]==revision)
    flat=[f"P{i:04d}" for i in range(bank["flatCount"]) if i!=501 or s["p0501InG0"]]
    out=[]
    def group(id,parent,children):out.append({"id":id,"type":"group","parent":parent,"text":"","childIds":children,"shape":True})
    def paragraph(id,parent):
        special={"Before":bank["before"],"After":bank["after"],"P0500":s["p0500"],"N0":bank["n0"],"N1":"foreign display" if dirty else s["n1"],"Q":bank["q"],"Z":bank["z"]}
        out.append({"id":id,"type":"paragraph","parent":parent,"text":special.get(id,"row "+id[1:]+" é"),"childIds":[],"shape":True})
    for id in s["rootIds"]:
        if id=="G0":
            group(id,None,flat+["G1"])
            for p in flat:paragraph(p,id)
            group("G1",id,s["nestedIds"])
            for p in s["nestedIds"]:paragraph(p,"G1")
        else:paragraph(id,None)
    require(len(out)==s["rowCount"] and sum(x["type"]=="paragraph" for x in out)==s["textCount"],"independent-literal-row-count")
    return s,out

def mutation(kind,target,added=(),removed=(),old=None):
    return {"type":kind,"target":target,"oldValue":old,"attribute":None,"added":list(added),"removed":list(removed)}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ("bun","browser","receipt-dir"):p.add_argument("--"+n,type=Path,required=True)
    p.add_argument("--unimplemented-red",action="store_true",help="Only the genuinely missing keyed source RED; never an acceptance path.")
    args=p.parse_args();out=args.receipt_dir.resolve();require(not out.exists() and ROOT not in out.parents,"fresh-external-receipt");out.mkdir()
    result={"schema":"solace.dom003-keyed-recording-browser-v1","scope":"Original finite read-only unmarked group/paragraph projection, actual Chromium and public checked deterministic recording only; no native multiblock typing, Rust engine, installed package, selection mapping, latency or broader target claim.","status":"Not run","browserExecuted":False,"developerUnimplementedRed":args.unimplemented_red,"stages":[]};error=None
    try:
        require(__debug__,"optimized-python-refused")
        if args.unimplemented_red:require(not (ROOT/"packages/dom/src/reconcile.ts").exists(),"unimplemented-red-source-must-be-absent")
        before=source(args.unimplemented_red);result["source"]=before
        bun=args.bun.resolve(strict=True);browser=args.browser.resolve(strict=True)
        require(read(bun)["sha256"]==BUN_SHA and read(browser)["sha256"]==CHROMIUM_SHA,"reviewed-tool-pin")
        require(subprocess.check_output([str(bun),"--revision"]).decode().strip()=="1.5.0+9749a871a","reviewed-bun")
        require(importlib.metadata.version("playwright")=="1.62.0","reviewed-playwright")
        bank=json.loads((HERE/"keyed-expectations-v1.json").read_bytes());result["fixture"]=read(HERE/"keyed-expectations-v1.json")
        bundle=out/"fixture.mjs";meta=out/"metafile.json"
        built=subprocess.run([str(bun),"build","packages/dom/tests/keyed-fixture.ts","--target=browser","--format=esm","--outfile="+str(bundle),"--metafile="+str(meta)],cwd=ROOT,capture_output=True,timeout=60)
        (out/"build.log").write_bytes(built.stdout+built.stderr);result.update(buildExit=built.returncode,buildLog=read(out/"build.log"));require(built.returncode==0,"actual-keyed-browser-build")
        graph=json.loads(meta.read_bytes());result.update(bundle=read(bundle),metafile=read(meta));
        expected={"packages/dom/tests/keyed-fixture.ts","packages/dom/src/mount.ts",*[f"packages/sdk/src/{n}.ts" for n in SDK]}
        if not args.unimplemented_red:expected.update(("packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts"))
        require(set(graph["inputs"])==expected and len(graph["outputs"])==1 and not next(iter(graph["outputs"].values()))["imports"],"actual-keyed-graph-scope")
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
                    page.set_content(HTML);page.add_script_tag(content=bundle.read_text(),type="module");page.wait_for_function("typeof window.keyedFixture==='object'")
                    acts=bank["actions"];checkpoint={}
                    def observe(id,value=None):
                        actual=page.evaluate("keyedFixture.read()") if value is None else value
                        result["stages"].append({"id":id,"actual":actual});checkpoint[id]=actual;return actual
                    def expected_commands(count):
                        out=[]
                        for e in acts[:count]:
                            c={"documentId":bank["documentId"],"lineageId":bank["lineageId"],"revision":e["base"]}
                            out.append({"context":c,"command":{"context":c,"operations":e["operations"],"selection":{"kind":"unrequested"},"history":{"kind":"command"}}})
                        return out
                    def authority(row,revision,calls,captures):
                        require(row["authorityRevision"]==revision and row["calls"]==calls and row["commands"]==expected_commands(calls)
                                and row["captures"]==captures and row["profile"]==bank["profile"],"actual-binding-ledger-"+revision)
                    def display(row,revision,dirty=False):
                        s,expected=literal_rows(bank,revision,dirty);d=row["display"]
                        actual=[{k:x[k] for k in ("id","type","parent","text","childIds","shape")} for x in d["rows"]]
                        require(actual==expected and d["roots"]==s["rootIds"] and d["rootShape"],"actual-display-"+revision)
                        ids=[x["wrapperToken"] for x in d["rows"]];texts=[x["textToken"] for x in d["rows"] if x["type"]=="paragraph"]
                        require(len(ids)==s["rowCount"] and len(set(ids))==len(ids) and len(texts)==s["textCount"] and None not in texts and len(set(ids+texts))==len(ids)+len(texts),"actual-node-identity-uniqueness")
                    def ready(row,revision,calls,captures):
                        c={"documentId":bank["documentId"],"lineageId":bank["lineageId"],"revision":revision}
                        require(row["status"]=="ready" and row["context"]==c and row["sdkContext"]==c and row["connected"] and row["rootOwnedCount"]==1
                                and row["sentinel"]=="host keyed sentinel" and not row["editable"] and not row["surfaceEditable"],"baseline-keyed-ready" if revision=="r0" else "keyed-ready-"+revision)
                        authority(row,revision,calls,captures);display(row,revision)
                    def identity(row,wrappers,texts,added=(),removed=(),replaced=()):
                        actual=row["display"]["identities"]
                        require(actual["stableWrappers"]==wrappers and actual["stableTexts"]==texts and sorted(actual["added"])==sorted(added)
                                and sorted(actual["removed"])==sorted(removed) and sorted(actual["replaced"])==sorted(replaced),"actual-stable-identity")
                    def focus(row):
                        f=bank["focus"];require(row["focus"]==f["id"] and row["selection"]=={"anchor":f["id"],"focus":f["id"],"anchorOffset":f["offset"],"focusOffset":f["offset"],"collapsed":True},"unrelated-native-focus-selection")
                    def command(base):
                        action=next(x for x in acts if x["base"]==base);value=page.evaluate("r=>keyedFixture.command(r)",base)
                        require(value["result"]=={"kind":"changed","baseRevision":base,"context":{"documentId":bank["documentId"],"lineageId":bank["lineageId"],"revision":action["next"]},"changes":action["changes"]},"actual-checked-authority-result")
                        result.setdefault("actualCommandResults",[]).append(value["result"]);return value["actual"]
                    pending=observe("pending",page.evaluate("b=>keyedFixture.begin(b)",bank));require(pending["status"]=="mounting" and not pending["editable"] and pending["calls"]==0 and pending["captures"]==1 and pending["display"]["rows"]==[],"keyed-initial-fence")
                    r=observe("ready",page.evaluate("keyedFixture.release()"));ready(r,"r0",0,1)
                    require(r["mutations"]==[mutation("childList","$root",["Before","G0","After"])],"actual-initial-mutation")
                    r=observe("focus",page.evaluate("keyedFixture.focus()"));focus(r);identity(r,1006,1004);require(not r["mutations"],"focus-no-render-write")
                    r=observe("readonly",page.evaluate("keyedFixture.readonly()"));ready(r,"r0",0,1);focus(r);identity(r,1006,1004);require(not r["mutations"],"readonly-no-editable-write")
                    r=observe("edit-r1",command("r0"));ready(r,"r1",1,1);focus(r);identity(r,1006,1004);require(r["mutations"]==[mutation("characterData","P0500",old="row 0500 é")],"one-block-exact-actual-mutation")
                    r=observe("insert-r2",command("r1"));ready(r,"r2",2,1);focus(r);identity(r,1006,1004,["Q"]);require(r["mutations"]==[mutation("childList","G1",["Q"])],"insert-only-parent-mutation")
                    r=observe("move-r3",command("r2"));ready(r,"r3",3,1);focus(r);identity(r,1007,1005);require(r["mutations"]==[mutation("childList","G0",removed=["P0501"]),mutation("childList","G1",["P0501"])],"move-only-source-target-mutations")
                    r=observe("delete-r4",command("r3"));ready(r,"r4",4,1);focus(r);identity(r,1006,1004,removed=["Q"]);require(r["mutations"]==[mutation("childList","G1",removed=["Q"])],"delete-only-parent-mutation")
                    r=observe("root-move-r5",command("r4"));ready(r,"r5",5,1);focus(r);identity(r,1006,1004);require(r["mutations"]==[mutation("childList","$root",removed=["After"]),mutation("childList","$root",["After"])],"root-move-only-actual-node")
                    r=observe("gap",page.evaluate("keyedFixture.gap()"));require(r["status"]=="needs-snapshot" and r["context"] is None and not r["editable"] and r["sdkContext"]["revision"]=="r5","gap-stale-base-fenced");authority(r,"r7",5,1);display(r,"r5");identity(r,1006,1004);focus(r);require(not r["mutations"],"gap-no-dom-write")
                    r=observe("recover-r7",page.evaluate("keyedFixture.recover()"));ready(r,"r7",5,2);identity(r,0,0,replaced=[x["id"] for x in r["display"]["rows"]]);require(r["mutations"]==[mutation("childList","$root",["After","Before","G0"], ["After","Before","G0"])],"explicit-recovery-render")
                    r=observe("refocus-r7",page.evaluate("keyedFixture.focus()"));focus(r);identity(r,1006,1004);require(not r["mutations"],"refocus-no-write")
                    r=observe("mixed-r8-held",command("r7"));require(r["status"]=="needs-snapshot" and r["context"] is None and r["sdkContext"]["revision"]=="r8","unqualified-mixed-structural-held");authority(r,"r8",6,2);display(r,"r7");identity(r,1006,1004);focus(r);require(not r["mutations"],"unqualified-mixed-no-partial-write")
                    r=observe("recover-r8",page.evaluate("keyedFixture.recover()"));ready(r,"r8",6,3);identity(r,0,0,["Z"],["P0501"],replaced=[x["id"] for x in r["display"]["rows"] if x["id"]!="Z"]);require(r["mutations"]==[mutation("childList","$root",["After","Before","G0"],["After","Before","G0"])],"mixed-explicit-recovery")
                    page.evaluate("keyedFixture.dirty()");page.wait_for_function("keyedFixture.status()==='needs-snapshot'");r=observe("dirty");require(r["status"]=="needs-snapshot" and r["context"] is None,"dirty-external-held");authority(r,"r8",6,3);display(r,"r8",True);identity(r,1006,1004);require(r["mutations"]==[mutation("characterData","N1",old="nested neighbor?")],"dirty-only-external-mutation")
                    r=observe("recover-dirty",page.evaluate("keyedFixture.recover()"));ready(r,"r8",6,4);identity(r,0,0,replaced=[x["id"] for x in r["display"]["rows"]]);require(r["mutations"]==[mutation("childList","$root",["After","Before","G0"],["After","Before","G0"])],"dirty-explicit-recovery")
                    r=observe("finish",page.evaluate("keyedFixture.finish()"));authority(r,"r8",6,4);require(r["status"]=="disposed" and r["sessionState"]=="disposed" and r["rootOwnedCount"]==0 and not r["connected"] and r["sentinel"]=="host keyed sentinel" and r["detaches"]==r["releases"]==1,"keyed-host-owned-teardown")
                    result.update(consoleCount=len(console),pageErrorCount=len(errors),requestCount=len(requests));require(not console and not errors and not requests,"local-runtime")
                finally:ctx.close()
            finally:loaded.close()
        require(source(args.unimplemented_red)==before,"source-inputs-unchanged");require(not args.unimplemented_red,"unimplemented-red-is-not-qualification");result["sourceUnchanged"]=True;result["status"]="Pass"
    except Exception as exc:error=str(exc);result["failureCode"]=error
    finally:(out/"receipt.json").write_text(json.dumps(result,indent=2,sort_keys=True,ensure_ascii=False)+"\n")
    print("DOM-003 browser "+result["status"])
    if result["status"]!="Pass":print(error);raise SystemExit(1 if result["browserExecuted"] else 4)
if __name__=="__main__":main()
