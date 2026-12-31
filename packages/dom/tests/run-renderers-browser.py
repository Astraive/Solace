#!/usr/bin/env python3
"""DOM-015: actual isolated registered known decoration in sandboxed Chromium.
The finite injected SDK recording is not Rust/WASM or a plugin security sandbox.
"""
from __future__ import annotations
import argparse, hashlib, importlib.metadata, json, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parents[3]
HERE=Path(__file__).resolve().parent
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
CHROMIUM_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
HISTORICAL_BASE="774167f2aec5e905923dc663bb50ed498f17da01"
HISTORICAL_TREE="e740807539cea4a5245124bb82dceafa13fbb977"
BASE="29b4b8ce4d82a7041c3b355ff2af0979b4db1536"
BASE_TREE="6bf9841e550cd6983855846e0d274f637848ae63"
OLD_RENDERER_SHA="1933e6108edaa5c034732a5b91976d094ebb28e012b295e2d536c91162fad146"
BANK=HERE/"renderer-expectations-v1.json"
BANK_SHA="a47a420aefda95786e9e4bfc3cf994d9a4ecc1ccd9645151afa21c968b9b3930"
SUPPLEMENT=HERE/"renderer-stale-container-expectations-v1.json"
SUPPLEMENT_SHA="5d32fdd595267dcfd744ec48a6734699ce63f1d06bd0c9be5594f2b0bdb60b44"
JOINED=HERE/"renderer-joined-admission-v1.json"
JOINED_SHA="f81cb89daa2f14b126475477c3af288855fe7916167b15d814aad55578d66d56"
SDK=("index","session","commands","changes","extensions","selection","effects","document-io")
HTML='<!doctype html><meta charset="utf-8"><title>Original block decoration fixture</title><main><section id="editing-host"></section><aside id="decoration-slot"><span id="slot-sentinel">Host note</span></aside><button id="control">Host control</button></main>'
EXPECTED_GRAPH={"packages/dom/tests/renderer-fixture.ts","packages/dom/src/renderers.ts","packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/dom/src/input/before-input.ts",*[f"packages/sdk/src/{n}.ts" for n in SDK]}
def pin(raw):return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}
def read(p):return pin(p.read_bytes())
def require(ok,reason):
    if not ok:raise RuntimeError(reason)
def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT).decode().strip()
def git_raw(*args):return subprocess.check_output(["git",*args],cwd=ROOT)
def subset(actual,expected,path):
    if isinstance(expected,dict):
        require(isinstance(actual,dict) and expected.keys()<=actual.keys(),path+"-keys")
        for k,v in expected.items():subset(actual[k],v,path+"."+k)
    elif isinstance(expected,list):
        require(isinstance(actual,list) and len(actual)==len(expected),path+"-length")
        for i,v in enumerate(expected):subset(actual[i],v,path+"."+str(i))
    else:require(type(actual)==type(expected) and actual==expected,path+"-literal")
def source():
    names=EXPECTED_GRAPH|{"packages/dom/tests/renderer-expectations-v1.json","packages/dom/tests/renderer-stale-container-expectations-v1.json","packages/dom/tests/renderer-joined-admission-v1.json","packages/dom/tests/run-renderers-browser.py","packages/dom/tests/tsconfig.renderers.json","package.json","bun.lock","Cargo.lock","packages/sdk/package.json","packages/dom/src/selection-map.ts","packages/dom/tests/keyed-expectations-v1.json","packages/dom/tests/mount-expectations-v1.json","docs/architecture/sdk-and-adapters.md","docs/architecture/monorepo-layout.md"}
    require(git("status","--porcelain","--untracked-files=all")=="","clean-measured-source")
    revision=git("rev-parse","HEAD");tree=git("rev-parse","HEAD^{tree}")
    require(git("rev-parse",HISTORICAL_BASE+"^{tree}")==HISTORICAL_TREE and git("rev-parse",BASE+"^{tree}")==BASE_TREE
        and git("merge-base",BASE,revision)==BASE and git("merge-base",HISTORICAL_BASE,BASE)==HISTORICAL_BASE,"accepted-source-identity")
    changes=set(git("diff","--name-only",BASE+".."+revision).splitlines())
    require(changes=={n for n in names if n.startswith("packages/dom/tests/renderer-") or n in (
        "packages/dom/src/renderers.ts","packages/dom/tests/run-renderers-browser.py","packages/dom/tests/tsconfig.renderers.json")},"isolated-measured-path-inventory")
    require(all(read(ROOT/n)==pin(git_raw("show",revision+":"+n)) for n in names),"source-git-byte-identity")
    return {"revision":revision,"tree":tree,"accepted":{"revision":BASE,"tree":BASE_TREE},"pins":{n:read(ROOT/n) for n in sorted(names)}}
def validate_bank(bank,result):
    require(result["fixture"]["sha256"]==BANK_SHA and bank["schema"]=="solace.dom015-independent-registered-paragraph-decoration-runner-v1","independent-bank-pin")
    admitted=bank["source"];require(admitted["revision"]==HISTORICAL_BASE and admitted["tree"]==HISTORICAL_TREE,"independent-historical-source")
    for n,p in admitted["pins"].items():
        require(pin(git_raw("show",HISTORICAL_BASE+":"+n))==p,"independent-historical-source-pin-"+n)
    require(len(bank["scenarios"])==16 and len({x["scenario"] for x in bank["scenarios"]})==16,"independent-scenario-inventory")
    result["descriptorSourceSha256"]=BANK_SHA
    result["independentHistoricalPins"]=admitted["pins"]
def validate_joined(bank,result):
    raw=JOINED.read_bytes();joined=json.loads(raw);result["joinedAdmission"]=pin(raw)
    require(result["joinedAdmission"]["sha256"]==JOINED_SHA and joined["status"]=="Not run" and
        joined["schema"]=="solace.dom015-independent-joined-current-basis-v1","independent-joined-pin")
    curr=joined["acceptedSource"];hist=joined["historicalSource"]
    require(curr["revision"]==BASE and curr["tree"]==BASE_TREE and hist["revision"]==HISTORICAL_BASE and hist["tree"]==HISTORICAL_TREE
        and hist["sourcePins"]==bank["source"]["pins"] and joined["banks"]=={"original":result["fixture"],"supplement":result["supplement"]},"joined-source-and-banks")
    require(git("show","-s","--format=%P",BASE).split()==joined["provenance"]["normalAcceptedParents"],"actual-accepted-normal-parents")
    require(len(curr["sourcePins"])==14 and len(hist["sourcePins"])==13 and hist["unchangedHistoricalCount"]==12,"independent-joined-source-counts")
    changed={n:{"before":p,"after":curr["sourcePins"][n]} for n,p in hist["sourcePins"].items() if p!=curr["sourcePins"].get(n)}
    additions={n:p for n,p in curr["sourcePins"].items() if n not in hist["sourcePins"]}
    require(changed==hist["changedHistoricalSources"] and set(changed)=={"packages/dom/src/mount.ts"}
        and additions==hist["newConsumedSource"] and set(additions)=={"packages/dom/src/input/before-input.ts"},"exact-joined-consumed-deltas")
    for n,p in curr["sourcePins"].items():
        require(pin(git_raw("show",BASE+":"+n))==p and read(ROOT/n)==p,"independent-current-source-pin-"+n)
    result["independentAcceptedPins"]=curr["sourcePins"];result["independentChangedConsumedPins"]={"changed":changed,"added":additions}
def invariants(actual,bank):
    fixture=bank["fixture"];manifest=json.loads(json.dumps(fixture["sdkRegistry"]["manifest"]))
    manifest["origin"]["sourceSha256"]=BANK_SHA
    require(actual["registry"]=={"contract":fixture["sdkRegistry"]["contract"],"compatibility":manifest["compatibility"],"extensions":[manifest]},"actual-registered-descriptor")
    for stage in actual["stages"]:
        tag=actual["scenario"]+"-"+stage["id"]
        require(all(stage[x] is True for x in ("sentinelSame","siblingControlSame","focusedControl","pSame","qSame","projectionFrozen","copied","containerIdentity")),"actual-host-and-copy-identity-"+tag)
        require(stage["sentinelText"]=="Host note" and stage["qText"]=="sky","actual-sibling-text-"+tag)
        require(stage["opens"]==stage["captures"]==stage["subscribes"]==1 and stage["detaches"]==stage["releases"]==stage["preflightInspects"]==0,"actual-authority-lifecycle-"+tag)
        require(stage["surfaceEditable"] is False and stage["actualContentEditable"] is False,"actual-readonly-surface-"+tag)
        revision=stage["authorityRevision"];expected_context=fixture[revision]
        if stage["surfaceConnected"]:
            require(stage["selection"]=={"anchorQ":True,"focusQ":True,"anchorOffset":2,"focusOffset":1},"actual-native-selection-"+tag)
            if actual["scenario"]=="dirty-native-text" and stage["id"] in ("dirty-state-check","disposed"):
                require(stage["surfaceState"]=="needs-snapshot" and stage["surfaceContext"] is None and stage["pText"]=="foreign ink","actual-dirty-native-fence-"+tag)
            else:require(stage["surfaceContext"]==expected_context,"actual-surface-context-"+tag)
        require(stage["streamContext"]==expected_context and stage["streamView"]==fixture["views"][revision],"actual-checked-stream-"+tag)
        require(stage["invokes"]==([] if revision=="r0" else [{"context":fixture["r0"],"command":fixture["ordinaryCommand"]}]),"actual-only-host-command-"+tag)
        require(stage["commandResult"]==(None if revision=="r0" else fixture["changedReply"]),"actual-checked-result-"+tag)
        require(stage["ownChildren"] in (0,1),"actual-single-exterior-child-"+tag)
    require(actual["closed"]["subscribes"]==1,"actual-single-subscription")
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ("bun","browser","receipt-dir"):p.add_argument("--"+n,type=Path,required=True)
    p.add_argument("--focused-red",action="store_true",help="Run exactly two supplemental guards against the exact prior renderer, retain actual fail, never qualification.")
    args=p.parse_args();out=args.receipt_dir.resolve()
    require(not out.exists() and ROOT not in out.parents,"fresh-external-receipt")
    out.mkdir()
    result={"schema":"solace.dom015-renderer-browser-v1","scope":"sandboxed Chromium, genuine checked injected SDK recording, known exterior paragraph decoration only; not Rust/WASM, arbitrary plugin sandbox, or general editing/selection integration", "status":"Not run","browserExecuted":False,"scenarios":[]}
    error=None
    try:
        require(__debug__,"optimized-python-refused")
        before=source();result["source"]=before
        result["mode"]="focused-guard-red" if args.focused_red else "formal"
        require((read(ROOT/"packages/dom/src/renderers.ts")["sha256"]==OLD_RENDERER_SHA)==args.focused_red,"exact-focused-red-or-corrected-source")
        bun=args.bun.resolve(strict=True);browser=args.browser.resolve(strict=True)
        require(read(bun)["sha256"]==BUN_SHA and read(browser)["sha256"]==CHROMIUM_SHA,"reviewed-tool-pin")
        require(subprocess.check_output([str(bun),"--revision"]).decode().strip()=="1.5.0+9749a871a" and importlib.metadata.version("playwright")=="1.62.0","reviewed-tools")
        result["tools"]={"bun":read(bun),"chromium":read(browser),"playwright":"1.62.0"}
        data=BANK.read_bytes();bank=json.loads(data);result["fixture"]=pin(data)
        require(bank["status"]=="Not run","independent-expected-only-bank")
        validate_bank(bank,result)
        supplemental=SUPPLEMENT.read_bytes();supplement=json.loads(supplemental);result["supplement"]=pin(supplemental)
        require(result["supplement"]["sha256"]==SUPPLEMENT_SHA and supplement["status"]=="Not run" and supplement["originalBank"]==result["fixture"],"independent-supplement-pin")
        require([s["scenario"] for s in supplement["scenarios"]]==["dirty-native-text","container-mutated"],"exact-supplement-cases")
        validate_joined(bank,result)
        expectations=supplement["scenarios"] if args.focused_red else bank["scenarios"]+supplement["scenarios"]
        failures=[]
        bundle=out/"fixture.mjs";meta=out/"metafile.json"
        built=subprocess.run([str(bun),"build","packages/dom/tests/renderer-fixture.ts","--target=browser","--format=esm","--outfile="+str(bundle),"--metafile="+str(meta)],cwd=ROOT,capture_output=True,timeout=60)
        (out/"build.log").write_bytes(built.stdout+built.stderr);result.update(buildExit=built.returncode,buildLog=read(out/"build.log"));require(built.returncode==0,"actual-renderer-browser-build")
        graph=json.loads(meta.read_bytes());result.update(bundle=read(bundle),metafile=read(meta))
        require(set(graph["inputs"])==EXPECTED_GRAPH and len(graph["outputs"])==1 and not next(iter(graph["outputs"].values()))["imports"],"actual-renderer-graph-scope")
        result["graph"]={"inputs":sorted(graph["inputs"]),"externalImports":0,"html":pin(HTML.encode())}
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            loaded=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
            try:
                argv=loaded.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(loaded.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),"actual-browser-sandbox")
                result.update(browserExecuted=True,browserVersion=loaded.version,sandboxActualArgsVerified=True,status="Fail")
                for expectation in expectations:
                    ctx=loaded.new_context();console=[];errors=[];requests=[]
                    try:
                        ctx.route("**/*",lambda route:route.abort());page=ctx.new_page()
                        page.on("console",lambda e:console.append(e.type));page.on("pageerror",lambda e:errors.append(str(e)));page.on("request",lambda q:requests.append(q.url))
                        page.set_content(HTML);page.add_script_tag(content=bundle.read_text(),type="module")
                        page.wait_for_function("typeof rendererFixture==='object'")
                        actual=page.evaluate("args=>rendererFixture.run(args.scenario,args.sourceSha256)",{"scenario":expectation["scenario"],"sourceSha256":result["descriptorSourceSha256"]})
                        result["scenarios"].append({"actual":actual,"browser":{"consoleTypes":console,"pageErrors":errors,"requestCount":len(requests)}})
                        invariants(actual,bank)
                        require(not console and not errors and not requests,"local-only-error-free-"+expectation["scenario"])
                        try:subset(actual,{k:expectation[k] for k in ("scenario","stages","closed")},expectation["scenario"])
                        except RuntimeError as exc:
                            if not args.focused_red:raise
                            failures.append({"scenario":expectation["scenario"],"mismatch":str(exc)})
                        else:require(not args.focused_red,"expected-actual-guard-red")
                    finally:ctx.close()
            finally:loaded.close()
        require(source()==before,"measured-source-unchanged")
        if args.focused_red:
            result["expectedGuardFailures"]=failures
            require(failures==[{"scenario":"dirty-native-text","mismatch":"dirty-native-text.stages.2.state-literal"},
                {"scenario":"container-mutated","mismatch":"container-mutated.stages.1.state-literal"}],"exact-actual-guard-red")
            result["guardRedCalibrated"]=True
        else:result["status"]="Pass"
    except Exception as exc:
        error=str(exc);result["diagnostic"]=error
    (out/"receipt.json").write_text(json.dumps(result,indent=2,ensure_ascii=False,sort_keys=True)+"\n")
    print(result["status"],len(result["scenarios"]),pin((out/"receipt.json").read_bytes()))
    return 0 if result["status"]=="Pass" else 1
if __name__=="__main__":raise SystemExit(main())
