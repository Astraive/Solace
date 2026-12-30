"""SDK-009 actual scoped descriptor registration + genuine ordinary ABI5 command.

Isolated source-only proof; final public entry/package work belongs to serial
integration. No product renderer, plugin loading, history or custom schema.
"""
from __future__ import annotations
import argparse
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import threading

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
SPEC=importlib.util.spec_from_file_location("accepted_sdk004_runner",HERE/"run-commands-browser.py")
P=importlib.util.module_from_spec(SPEC); SPEC.loader.exec_module(P)
require,pin,read_bounded=P.require,P.pin,P.read_bounded
PRODUCT={"revision":"8fde20e62154df3f7b58678d5c9e877722c5633d","tree":"4cf917b000f2088984ac591e807fd5f3c1925323"}
ACCEPTED={"revision":"662c464b857d91cf712d838ab7ee4f79d23a8b51","tree":"71c485b0f523b9e2c6508f2823887a3c961a1aa7"}
PAIR="75db6caea107817371a3ade427b888b4625abb5a0dd6a23fb30a90ac31d5fc0e"
PRODUCER_SHA="db2851dd70857fb880bd602ef5e50cf24100cb7c16246b3e652c5e859c657fdc"
FIXTURE_REL="tests/fixtures/sdk/extensions-v1/fixture-v1.json"
FIXTURE_SHA="e26ad110c0b4015b7dfb647323bf603620ef7f27f3ea48725af307a574a7bd85"
DESCRIPTORS_REL="tests/fixtures/sdk/extensions-v1/descriptors-v1.json"
DESCRIPTORS_SHA="833aea7c357e5d1b9ac77f023e413ad131625f47a12af5e642c62baa2b214cb2"
INPUTS={k:v for k,v in P.INPUTS.items() if k!="lateDuplicate"}
PROCEDURES=(
    "packages/sdk/src/extensions.ts","packages/sdk/test/extensions.test.ts",
    "tests/browser/sdk/extensions-fixture.ts","tests/browser/sdk/tsconfig.extensions.json",
    "tests/browser/sdk/run-extensions-browser.py",FIXTURE_REL,DESCRIPTORS_REL,
    "tests/browser/sdk/commands-fixture.ts","tests/browser/sdk/run-commands-browser.py",
    "tests/browser/sdk/tsconfig.json","packages/sdk/src/index.ts","packages/sdk/src/session.ts",
    "packages/sdk/src/commands.ts","packages/sdk/package.json","packages/sdk/tsconfig.json",
)
ALLOWED_ISOLATED={
    "packages/sdk/src/extensions.ts","packages/sdk/test/extensions.test.ts",
    "tests/browser/sdk/extensions-fixture.ts","tests/browser/sdk/tsconfig.extensions.json",
    "tests/browser/sdk/run-extensions-browser.py",FIXTURE_REL,DESCRIPTORS_REL,
}
HTML=(b'<!doctype html><meta charset="utf-8"><title>SDK-009 known extension fixture</title>'
      b'<script type="module">import {runSdkExtensions} from "/sdk-extension-fixture.mjs";'
      b'window.runSdkExtensions=runSdkExtensions;</script>')

def git(*argv):return P.git(*argv).decode().strip()
def source_value(path,cap=262144):
    require(isinstance(path,str) and all(x not in ("",".","..") for x in path.split("/")),"source-path")
    p=ROOT
    for component in path.split("/"):
        p/=component;require(not p.is_symlink(),"source-path")
    require(p.is_file() and p.resolve().is_relative_to(ROOT),"source-path")
    return read_bounded(p,cap)

def admitted():
    raw=source_value(FIXTURE_REL,32768);fixture_pin=pin(raw)
    require(fixture_pin["sha256"]==FIXTURE_SHA,"fixture-admission-digest")
    fixture=json.loads(raw)
    require(fixture["schema"]=="solace.sdk009-fixture-admission.v1" and fixture["fixtureId"]=="sdk009-explicit-known-extension-command@1" and
            fixture["acceptedSource"]==ACCEPTED and all(fixture["productSource"][k]==v for k,v in PRODUCT.items()) and
            fixture["productSource"]["buildPairId"]==PAIR and fixture["productSource"]["producerReceiptSha256"]==PRODUCER_SHA and
            set(fixture["inputs"])==set(INPUTS) and fixture["artifactScope"]=="wasm007-explicit-exchange-v1" and
            fixture["fixtureRevision"]==1 and fixture["abiRevision"]==5,"fixture-schema")
    require(git("rev-parse",ACCEPTED["revision"]+"^{tree}")==ACCEPTED["tree"],"accepted-sdk-source")
    P.git("merge-base","--is-ancestor",ACCEPTED["revision"],"HEAD")
    changed=set(git("diff","--name-only",ACCEPTED["revision"],"HEAD").splitlines())
    require(changed<=ALLOWED_ISOLATED,"isolated-consumer-source-scope")
    source=P.current_source(PRODUCT)
    require(len({row["path"] for row in fixture["sourcePins"]})==len(fixture["sourcePins"]),"source-pin-inventory")
    for row in fixture["sourcePins"]:
        path=row["path"];expected={k:row[k] for k in ("bytes","sha256")}
        require(pin(P.git("show",ACCEPTED["revision"]+":"+path))==expected and pin(source_value(path))==expected,
                "accepted-source-pin")
    values={}
    for name,path in INPUTS.items():
        row=fixture["inputs"][name]
        require(row["path"]==path and type(row["bytes"]) is int and 0<row["bytes"]<=2048,"fixture-input-scope")
        data=source_value(path,row["bytes"])
        require(pin(data)=={k:row[k] for k in ("bytes","sha256")},"fixture-input-pin")
        values[name]=data
    descriptor=fixture["descriptorSource"]
    require(descriptor["path"]==DESCRIPTORS_REL and descriptor["sha256"]==DESCRIPTORS_SHA,"descriptor-source-scope")
    raw=source_value(DESCRIPTORS_REL,16384)
    require(pin(raw)=={k:descriptor[k] for k in ("bytes","sha256")},"descriptor-source-pin")
    values["descriptors"]=raw
    source["acceptedSdkSource"]=ACCEPTED
    source["extensionProcedurePins"]={p:pin(source_value(p)) for p in PROCEDURES}
    return fixture,values,source,fixture_pin

def exact_artifact(args,source):
    approved,served,identity=P.exact_artifact(args,source)
    raw=read_bounded(args.producer_receipt.resolve(),65536)
    require(pin(raw)["sha256"]==PRODUCER_SHA and json.loads(raw)["buildPairId"]==PAIR,"historical-producer-pin")
    return approved,served,identity

def validate(actual,fixture,values):
    wanted=fixture["expected"]
    require(actual["registeredOrder"]==wanted["registry"]["registeredOrder"] and
            actual["registryContract"]==wanted["registry"]["contract"] and actual["selectedApi"]==wanted["registry"]["selectedApi"],
            "actual-extension-order-and-api")
    declarations=json.loads(values["descriptors"])["orderedManifests"]
    require([{k:v for k,v in row.items() if k!="origin"} for row in actual["registeredDescriptors"]]==declarations,
            "actual-exact-declarative-source")
    a,b=actual["registeredDescriptors"]
    require([(e["id"],e["revision"]) for e in (a,b)]==[("fixture.structure",1),("fixture.text",2)] and
            all(e["origin"]["sourceSha256"]==DESCRIPTORS_SHA and e["api"]=={"major":1,"minimumMinor":0,"maximumMinor":0} for e in (a,b)),
            "actual-registered-identity")
    require(a["commands"]==[{"id":"fixture.structure.insert","operations":["insert"]}] and
            a["blocks"]==[{"id":"fixture.structure.group","blockType":"group"}] and
            b["blocks"]==[{"id":"fixture.text.paragraph","blockType":"paragraph"}] and not b["commands"] and
            a["renderers"]==[{"id":"fixture.structure.present","blockType":"group","target":"fixture.web"}] and not b["renderers"] and
            [(e["codecs"][0]["id"],e["codecs"][0]["direction"]) for e in (a,b)]==
            [("fixture.structure.read","read"),("fixture.text.write","write")],"actual-registered-role-metadata")
    expected_negatives={"duplicate":"duplicate-extension-id","incompatible-major":"incompatible-api-version",
        "incompatible-minor":"incompatible-api-version","unsupported-custom":"unsupported-capability",
        "duplicate-descriptor":"duplicate-descriptor-id"}
    require([row["case"] for row in actual["registrations"]]==list(expected_negatives),"negative-case-order")
    for row in actual["registrations"]:
        require(row["refused"]=={"kind":"refused","reason":expected_negatives[row["case"]]} and
                row["refused"]["reason"]==wanted["registrationRefusals"][row["case"]] and
                row["ledger"]==wanted["registrationRefusals"]["requiredLedger"],
                "actual-pre-session-refusal")
    require(actual["foreignPresentation"]==wanted["foreignPresentation"] and
            actual["resolvedRenderer"]==a["renderers"][0] and actual["presentations"]==0,
            "actual-host-owner-no-renderer-execution")
    require(actual["rejectedUnready"]==wanted["unready"] and actual["stale"]==wanted["stale"],"actual-pre-proposal-refusals")
    require([actual[k] for k in ("factoryOpens","proposals","invokes","releases","detached","hostNotifications","sdkNotificationCount","liveAfterClose")]
            ==[1,1,1,1,1,1,0,0],"actual-single-checked-command")
    initial,transition,after=actual["initial"],actual["acceptedTransition"],actual["after"]
    require(actual["resultKind"]=="changed" and initial["stamp"]=="1" and initial["baseRevision"]==initial["revision"]=="0" and
            transition=={**initial,"revision":"1"} and after=={**transition,"baseRevision":"1"},"actual-context-and-transition")
    require(actual["wireObservations"]==[pin(values["command"])],"actual-command-encoded-bytes")
    patch=bytes.fromhex(actual["patchHex"]);require(patch==values["compact"],"actual-compact-exact")
    changes=actual["compact"]
    require(changes["affectedIds"]==wanted["positive"]["affectedIds"] and
        changes["rootListChanged"]==wanted["positive"]["rootListChanged"] and
        changes["selection"]=={"kind":"mapped-caret","endpoint":wanted["positive"]["caret"]},
        "actual-compact-selection")
    require([(r["kind"],r["id"],r["parent"],r["index"],r["block"]) for r in changes["records"]]==[
        ("Insert","G3","G1",1,{"type":"group","headingLevel":0,"text":"","markRuns":[]}),
        ("Insert","P3","G3",0,{"type":"paragraph","headingLevel":0,"text":"solar ink","markRuns":[]})],
        "actual-ordered-records")
    require(actual["baselines"]==[
        {"revision":"0","chunks":1,**wanted["positive"]["baselineA"]},
        {"revision":"1","chunks":1,**wanted["positive"]["baselineB"]}],
        "actual-complete-baseline-pins")
    edited=bytes.fromhex(actual["editedHex"]);stale=bytes.fromhex(actual["staleHex"])
    require(edited==stale==values["expected"],"actual-canonical-and-stale-unchanged")
    return {"actual-edited.solace.json":edited,"after-stale.solace.json":stale,"actual-compact.scp1":patch}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root","approved-record","producer-receipt","browser-executable","bun-bin","receipt-dir"):
        parser.add_argument("--"+name,required=True,type=Path)
    args=parser.parse_args()
    out=P.fresh_receipt_dir(args.receipt_dir,(args.artifact_root,))
    receipt={"schema":"solace.sdk009-extension-browser-receipt.v1",
        "scope":"Actual isolated known-only extension descriptor registration and checked ordinary ABI5 command; no public package, SDK projection/history, custom schema or renderer execution claim.",
        "actualStatus":"Not run","browserExecuted":False}
    status,code="Not run",4
    try:
        require(__debug__,"optimized-python-refused")
        fixture,inputs,source,fixture_pin=admitted()
        approved,served,artifact=exact_artifact(args,source)
        browser,bun=args.browser_executable.resolve(),args.bun_bin.resolve()
        require(pin(read_bounded(browser,512*1024*1024))["sha256"]==P.BROWSER_SHA and
            importlib.metadata.version("playwright")=="1.62.0","verified-browser-prerequisite")
        require(pin(read_bounded(bun,256*1024*1024))["sha256"]==P.BUN_SHA and
            subprocess.check_output([str(bun),"--revision"],text=True).strip()=="1.5.0+9749a871a","verified-bun-prerequisite")
        home,cache=out/"home",out/"xdg-cache";home.mkdir();cache.mkdir()
        os.environ.update(HOME=str(home),XDG_CACHE_HOME=str(cache))
        env={"HOME":str(home),"XDG_CACHE_HOME":str(cache),"PATH":str(bun.parent)+":/usr/bin:/bin",
            "CI":"1","NO_COLOR":"1","GIT_CONFIG_NOSYSTEM":"1","GIT_CONFIG_GLOBAL":"/dev/null"}
        bundle=out/"sdk-extension-fixture.mjs"
        steps=[]
        for label,argv in (
            ("typed-host-check",[str(bun),"check","--no-script","-p","tests/browser/sdk/tsconfig.extensions.json"]),
            ("extension-fixture-bundle",[str(bun),"build","tests/browser/sdk/extensions-fixture.ts","--target=browser",
                "--format=esm","--packages=external","--outfile",str(bundle)]),
        ):
            step=P.run_tool(out,label,argv,env);steps.append(step);receipt["buildSteps"]=steps
            require(step["exitCode"]==0,"sdk-browser-bundle-failed")
        bundle_bytes=read_bounded(bundle,262144)
        receipt.update(source=source,artifact=artifact,fixtureManifest=fixture_pin,inputPins={name:pin(data) for name,data in inputs.items()},
            bundle=pin(bundle_bytes),browserSha256=P.BROWSER_SHA,bunSha256=P.BUN_SHA,playwrightVersion="1.62.0")
        served["/"]=(HTML,"text/html; charset=utf-8")
        served["/sdk-extension-fixture.mjs"]=(bundle_bytes,"text/javascript")
        for key,body in inputs.items():served["/input/"+key]=(body,"application/octet-stream")
        responses=[]
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_):pass
            def do_GET(self):
                if self.path not in served:self.send_error(404);return
                data,media=served[self.path]
                responses.append({"path":self.path,"status":200,"mime":media,**pin(data)})
                self.send_response(200)
                for key,value in (("Content-Type",media),("Content-Length",str(len(data))),("Cache-Control","no-store"),
                    ("Cross-Origin-Opener-Policy","same-origin"),("Cross-Origin-Embedder-Policy","require-corp")):
                    self.send_header(key,value)
                self.end_headers();self.wfile.write(data)
        http=ThreadingHTTPServer(("127.0.0.1",0),Handler)
        thread=threading.Thread(target=http.serve_forever,daemon=True);thread.start()
        origin=f"http://127.0.0.1:{http.server_address[1]}"
        errors,console,requests=[],[],[]
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                loaded=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,
                    timeout=60000,args=["--enable-automation"])
                try:
                    actual_args=loaded.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(loaded.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in actual_args),
                        "actual-sandbox-or-version")
                    receipt.update(browserExecuted=True,browserVersion=loaded.version,sandboxActualArgsVerified=True)
                    status,code="Fail",1
                    ctx=loaded.new_context()
                    try:
                        def local(url):
                            return (url.startswith(origin+"/") and url[len(origin):] in served or url.startswith("blob:"+origin+"/"))
                        ctx.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort())
                        page=ctx.new_page()
                        page.on("pageerror",lambda error:errors.append(type(error).__name__))
                        page.on("console",lambda message:console.append(message.type))
                        page.on("request",lambda request:requests.append(request.url))
                        page.goto(origin+"/",wait_until="load",timeout=60000)
                        page.wait_for_function("typeof window.runSdkExtensions === 'function'",timeout=30000)
                        require(page.evaluate("crossOriginIsolated"),"browser-isolation")
                        actual=page.evaluate("""async arg=>{
                          let timer;
                          try{return await Promise.race([window.runSdkExtensions(arg),
                            new Promise((_, reject)=>{timer=setTimeout(()=>reject(Error('fixture-watchdog')),45000);})]);}
                          finally{clearTimeout(timer);}
                        }""",{"approvedRecord":approved,"inputs":{name:pin(data) for name,data in inputs.items()}})
                        raw=P.example.V.canonical(actual)
                        require(0<len(raw)<=65536,"actual-observation-bound")
                        (out/"actual-observation.json").write_bytes(raw)
                        receipt["actualObservation"]=pin(raw)
                        paths=[url[len(origin):] for url in requests if url.startswith(origin+"/")]
                        expected_paths={"/","/sdk-extension-fixture.mjs","/dist/solace-bootstrap.mjs","/dist/artifact-manifest.json",
                            "/dist/generated/solace_wasm_bg.wasm","/dist/generated/solace_wasm.js"}|{"/input/"+key for key in inputs}
                        receipt.update(allRequestsLocal=all(local(url) for url in requests),pageErrorCount=len(errors),consoleCount=len(console),
                            requestCounts=dict(Counter(paths)),actualHttp=responses)
                        require(receipt["allRequestsLocal"] and not errors and not console and
                            Counter(paths)==Counter({p:1 for p in expected_paths}) and Counter(r["path"] for r in responses)==Counter(paths),
                            "actual-local-runtime-errors")
                        for row in responses:
                            data,media=served[row["path"]]
                            require(row["status"]==200 and row["mime"]==media and {k:row[k] for k in ("bytes","sha256")}==pin(data),
                                "actual-http-identity")
                        outputs=validate(actual,fixture,inputs)
                        exports=out/"export";exports.mkdir()
                        for name,data in outputs.items():(exports/name).write_bytes(data)
                        receipt["actualExports"]={name:pin(data) for name,data in outputs.items()}
                        receipt["actualCalls"]={k:actual[k] for k in ("factoryOpens","proposals","presentations","invokes","releases","detached",
                            "hostNotifications","sdkNotificationCount","liveAfterClose")}
                        receipt["actualBaselines"]=actual["baselines"]
                    finally:ctx.close()
                finally:loaded.close()
        finally:http.shutdown();http.server_close();thread.join(timeout=5)
        _,after_inputs,after_source,after_pin=admitted()
        require(after_inputs==inputs and after_pin==fixture_pin and after_source==source and
                exact_artifact(args,source)[2]==artifact,"source-input-artifact-changed")
        receipt["sourceInputsArtifactUnchanged"]=True
        status,code="Pass",0
    except Exception as error:
        receipt["failureCode"]=str(error) if isinstance(error,P.Refusal) else ("actual-browser-assertion" if status=="Fail" else "browser-prerequisite-unavailable")
        receipt["observedFailureType"]=type(error).__name__
        (out/"private-diagnostic.txt").write_text(str(error)[:16384])
    receipt["actualStatus"]=status; P.write_receipt(out/"browser-receipt.json",receipt)
    print(json.dumps({"actualStatus":status,"browserExecuted":receipt["browserExecuted"],"reason":receipt.get("failureCode"),
        "actualCalls":receipt.get("actualCalls")}))
    return code

if __name__=="__main__":
    raise SystemExit(main())
