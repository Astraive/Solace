#!/usr/bin/env python3
"""Actual private local packed React SSR/hydration; original ordinary ABI5, no engine auto-init."""
from __future__ import annotations
import argparse,base64,gzip,hashlib,importlib.util,importlib.metadata,json,os,re,shutil,subprocess,tarfile,threading,tomllib
from collections import Counter
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

HERE=Path(__file__).resolve().parent; ROOT=HERE.parents[3]
BASE="93ee660acde3cb7d00871f08e91fee17dd4cd9d8"; TREE="682ec763f8842096b89df9ca7a96dd4d7511ce81"
HISTORICAL_BASE="2150159406081e55b22225ef6a55d4c23892c96c"; HISTORICAL_TREE="3de20dc195796426fdd9b3b5574e253b1598b772"
JOINED_SHA="4371e978c5f522f8a9f8ab723e59addd2804bd66bc4aaee1a6fd6c56cfda4e84"
BANK_SHA="892b41f40e71423a65cc0bc0336f8cc5551b44a28ff453f71dc87d5aeafeb989"
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"; CHROMIUM_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
SDK_PACK={"bytes":31745,"sha256":"7e6f051ed8f6f66447f0f0fd782fe57bb94c0ee8f25f5bebf709cd6a562948d5"}
SDK_RECEIPT={"bytes":36841,"sha256":"be2005303a01307194ff5e4cbcce81741b7bad82756308001fca4e7209c9bfcc"}
SDK_MEASURED="40d7138b5e742c50afe7ed3633443334da76cac3"; SDK_TREE="b1e36f7ad97b12ecf09ce779af2646e04207d83b"
NAMES={"@types/react","@types/react-dom","csstype","react","react-dom","scheduler"}
SOURCE_FILES=("packages/dom/src/mount.ts","packages/dom/src/reconcile.ts","packages/react/src/editor-surface.tsx","packages/react/src/hydrated-surface.tsx","packages/react/src/ssr-entry.ts")
PROCEDURES=("independent-expectation-v1.json","joined-basis-v1.json","ssr.test.tsx","test_private_manifest.py","node-ssr.mjs","consumer-browser.tsx","consumer-types.tsx","consumer-negative.tsx","private-negative.ts","run-qualification.py")
MIRROR=SOURCE_FILES[:2]; OLD=b'from "../../sdk/src/index.js"'; NEW=b'from "solace-sdk"'
PUBLIC_ROLES=("dist/ssr-entry.js","dist/ssr-entry.d.ts","dist/hydrated-surface.d.ts")
PRIVATE_DECLS={"editor-surface.d.ts","_.._/_.._/dom/src/mount.d.ts","_.._/_.._/dom/src/reconcile.d.ts"}  # compiler output only
MAX=16*1024*1024
def require(value,code):
    if not value:raise ValueError(code)
def pin(data):return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
def read(path,maximum=MAX):
    require(path.is_file() and not path.is_symlink() and path.stat().st_size<=maximum,"regular-file-role")
    data=path.read_bytes();require(len(data)<=maximum,"file-extent");return data
def hfile(path):
    h=hashlib.sha256();size=0
    require(path.is_file() and not path.is_symlink(),"regular-tool-role")
    with path.open("rb") as f:
        for b in iter(lambda:f.read(1024*1024),b""):h.update(b);size+=len(b)
    return {"bytes":size,"sha256":h.hexdigest()}
def encoded(obj):return (json.dumps(obj,indent=2,sort_keys=True)+"\n").encode()
def write(path,obj):path.write_bytes(encoded(obj))
def git(root,*args):return subprocess.check_output(["git","-C",str(root),*args],timeout=30)
def gstr(root,*args):return git(root,*args).decode().strip()
def module(name,path):
    spec=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);return m
P=module("wasm_package_support",ROOT/"tests/browser/wasm/packaged-consumer-support.py")
R=module("accepted_react_source_support",ROOT/"packages/react/tests/run-react-browser.py")
def source_state(bank,joined):
    require(__debug__,"optimized-python-refused")
    require(not git(ROOT,"status","--porcelain=v1","--untracked-files=all"),"source-dirty")
    require(gstr(ROOT,"rev-parse",BASE+"^{tree}")==TREE and subprocess.run(["git","-C",str(ROOT),"merge-base","--is-ancestor",BASE,"HEAD"],check=False).returncode==0,"source-base")
    expected={*SOURCE_FILES[3:],"packages/react/packaging/manifest-v1.json",*(str(HERE.relative_to(ROOT)/n) for n in PROCEDURES)}
    require(set(gstr(ROOT,"diff","--name-only",BASE,"HEAD").splitlines())==expected,"isolated-source-inventory")
    require(joined["schema"]=="solace.react004-joined-basis.v1" and joined["issue"]==207 and joined["status"]=="Not run","joined-admission-scope")
    historical=joined["historicalSource"];accepted=joined["acceptedSource"]
    require(historical["revision"]==HISTORICAL_BASE and historical["tree"]==HISTORICAL_TREE and historical["bank"]==pin(read(HERE/"independent-expectation-v1.json")) and
            gstr(ROOT,"rev-parse",HISTORICAL_BASE+"^{tree}")==HISTORICAL_TREE and accepted["revision"]==BASE and accepted["tree"]==TREE,"joined-basis")
    require(joined["currentExpected"]=={"sourceFixture":bank["originalFixture"],"model":bank["model"],"targets":bank["targets"],"expectedLedger":bank["lifecycleLedgerExpected"]},"independent-expectations-unchanged")
    oldpins=bank["acceptedSource"]["pins"];newpins=accepted["pins"];require(set(oldpins)==set(newpins) and len(oldpins)==22,"joined-exact-source-inventory")
    changes={p:{"before":oldpins[p],"after":newpins[p]} for p in oldpins if oldpins[p]!=newpins[p]}
    require(changes==joined["changedHistoricalSources"] and set(changes)==set(MIRROR),"exact-two-consumed-dom-deltas")
    pins={}
    for path,want in oldpins.items():
        require(pin(git(ROOT,"show",HISTORICAL_BASE+":"+path))==want,"historical-original-pin")
        b=read(ROOT/path);require(pin(b)==newpins[path] and git(ROOT,"show",BASE+":"+path)==b,"joined-current-source-pin");pins[path]=newpins[path]
    unconsumed=joined["unconsumedSelectionMap"];p=unconsumed["path"];b=read(ROOT/p)
    require(p=="packages/dom/src/selection-map.ts" and pin(b)==unconsumed["pin"] and git(ROOT,"show",BASE+":"+p)==b and
            all(b'from "./selection-map.js"' not in read(ROOT/n) and b'from "./selection-map.ts"' not in read(ROOT/n) for n in SOURCE_FILES),"unconsumed-current-selection-map")
    pins[p]=pin(b)
    for path in expected:
        b=read(ROOT/path);require(git(ROOT,"show","HEAD:"+path)==b,"current-source-pin");pins[path]=pin(b)
    return {"sourceRevision":gstr(ROOT,"rev-parse","HEAD"),"sourceTree":gstr(ROOT,"rev-parse","HEAD^{tree}"),"acceptedSource":BASE,"acceptedTree":TREE,"historicalSource":HISTORICAL_BASE,"historicalTree":HISTORICAL_TREE,"joinedAdmission":pin(read(HERE/"joined-basis-v1.json")),"consumedDomChanges":changes,"unconsumedSelectionMap":unconsumed,"pins":pins}
def copied_cache(source,target):
    original=cache_inventory(source);expected=cache_identity(original)
    require(expected=={"entries":2822,"sha256":"fdedc9736b80cc6931e459410cb6958aedf5ed8c695a443df8ec60f1e07bdc08"},"cache-provenance")
    shutil.copytree(source,target,symlinks=True);require(cache_inventory(target)==original,"cache-copy-drift")
    return expected,lambda tars,files: verify_local_cache_additions(source,target,original,tars,files)

def cache_inventory(root):
    root=root.resolve();rows={}
    for p in sorted(root.rglob("*")):
        name=p.relative_to(root).as_posix()
        if p.is_symlink():
            require(p.resolve(strict=True).is_relative_to(root),"cache-link-escape")
            rows[name]={"path":name,"relativeLink":os.readlink(p)}
        elif p.is_file():
            b=read(p);rows[name]={"path":name,"sizeBytes":len(b),"sha256":pin(b)["sha256"]}
        else:require(p.is_dir(),"cache-file-role")
    return rows

def cache_identity(rows):
    return {"entries":len(rows),"sha256":hashlib.sha256(json.dumps(list(rows.values()),sort_keys=True,separators=(",",":")).encode()).hexdigest()}

def verify_local_cache_additions(source,target,original,tars,files):
    # Bun caches the three local tarballs on install. No registry row or
    # original physical file/link may change; no other addition is allowed.
    actual=cache_inventory(target)
    require(cache_inventory(source)==original and all(actual.get(k)==v for k,v in original.items()),"registry-cache-drift")
    added=set();records={}
    require(set(tars)==set(files)=={"solace-sdk","solace-react",P.PACKAGE_NAME},"exact-local-cache-tar-list")
    for name,tar in sorted(tars.items()):
        raw=read(tar);directory="@T@sha512-"+hashlib.sha512(raw).hexdigest()[:32]+"@@@1"
        physical=target/directory;alias=target/name/directory
        require(alias.is_symlink() and alias.resolve(strict=True)==physical.resolve(strict=True) and physical.resolve(strict=True).is_relative_to(target.resolve()),"exact-local-tar-cache-alias")
        expected=P.expected_installed(files[name],raw);observed=P.verify_tree(physical,expected)
        added.update(directory+"/"+role for role in expected);added.add(name+"/"+directory)
        records[name]={"tar":pin(raw),"directory":directory,"roleCount":len(observed),
            "roleInventory":pin(encoded(observed)),"aliasRelative":name+"/"+directory,"containedTarget":directory,
            "integrityMetadata":pin(expected[".bun-tag"])}
    require(set(actual)-set(original)==added and len(added)==28 and len(actual)==2850,"exact-local-cache-additions")
    return {"originalRegistryIdentity":cache_identity(original),"originalRegistryUnchanged":True,"postEntries":len(actual),"localTarAdditions":len(added),"localTarRecords":records}
def actual_historical_producer(build,bank):
    row=bank["proposedProducerReuse"]
    revision=row["sourceRevision"];tree=row["sourceTree"]
    require(gstr(ROOT,"rev-parse",revision+"^{tree}")==tree,"historical-producer-tree")
    for path,identity in row["relevantGitExactInventory"].items():
        require(gstr(ROOT,"ls-tree",revision,path)==identity and gstr(ROOT,"ls-tree",BASE,path)==identity and gstr(ROOT,"ls-tree","HEAD",path)==identity,"historical-build-input-drift")
    source={"sourceRevision":revision,"sourceTree":tree,"cargoLockSha256":pin(read(ROOT/"Cargo.lock"))["sha256"],"bunLockSha256":pin(read(ROOT/"bun.lock"))["sha256"],"rustToolchainConfigSha256":pin(read(ROOT/"rust-toolchain.toml"))["sha256"]}
    approved,proof,artifacts=P.verified_artifact(build,source)
    require(pin(read(build/"approved-build-candidate.json"))==row["actualApprovedRecord"] and proof["producerReceipt"]==row["actualBuildReceipt"] and proof["buildPairId"]==row["actualPair"] and proof["producerArtifactRows"]==row["actualEightRoles"],"historical-actual-producer")
    receipt=json.loads(read(build/"browser-build-receipt.json"));locks={(p["name"],p["version"]):p["checksum"] for p in tomllib.loads(read(ROOT/"Cargo.lock").decode())["package"] if "checksum" in p}
    require(len(locks)==len(receipt["lockedArchives"])==20,"historical-lock-archives")
    for archive in receipt["lockedArchives"]:
        name,ver=archive["name"],archive["version"];files=list((build/"cargo-home/registry/cache").glob("*/"+name+"-"+ver+".crate"))
        require(len(files)==1 and locks[(name,ver)]==archive["sha256"] and hfile(files[0])=={"bytes":archive["sizeBytes"],"sha256":archive["sha256"]},"historical-archive-pin")
    return {**proof,"archiveCount":20,"historicalBrowserRuntime":"Not run","currentBuildNotPerformed":True},approved,artifacts
def actual_historical_sdk(tar,receipt_path,source):
    require(hfile(tar)==SDK_PACK and hfile(receipt_path)==SDK_RECEIPT,"sdk-pack-pin")
    receipt=json.loads(read(receipt_path));require(receipt["status"]=="Pass" and receipt["source"]["sourceRevision"]==SDK_MEASURED and receipt["source"]["sourceTree"]==SDK_TREE,"sdk-pack-source")
    require(gstr(source,"rev-parse","HEAD")==SDK_MEASURED and gstr(source,"rev-parse","HEAD^{tree}")==SDK_TREE and not git(source,"status","--porcelain=v1","--untracked-files=all"),"sdk-measured-source")
    for n in ("packages/sdk/src","packages/sdk/package.json","packages/sdk/scripts","packages/sdk/tsconfig.json","bun.lock","Cargo.lock","package.json"):
        require(git(source,"ls-tree","HEAD",n)==git(ROOT,"ls-tree","HEAD",n),"sdk-pack-source-drift")
    expected={"package.json":read(ROOT/"packages/sdk/package.json")}
    with tarfile.open(tar,"r:gz") as archive:
        for row in receipt["artifacts"]:
            name=row["path"];raw=archive.extractfile("package/"+name).read()
            require(pin(raw)=={"bytes":row["sizeBytes"],"sha256":row["sha256"]},"sdk-public-role-pin");expected[name]=raw
    require(len(expected)==10,"sdk-package-roles")
    roles=P.verify_tarball(tar,expected)
    return {"sourceRevision":SDK_MEASURED,"sourceTree":SDK_TREE,"receipt":SDK_RECEIPT,"archive":SDK_PACK,"roles":roles,"currentBuildNotPerformed":True},expected
def stage_tree(root,files):
    root.mkdir()
    for name,raw in files.items():
        path=root/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(raw)
    P.verify_tree(root,files)
def root_manifest(name,tars):
    return {"name":name,"version":"0.0.0","private":True,"type":"module",
            "dependencies":{"react":"19.3.1","react-dom":"19.3.1",**{n:"file:../pack/"+t.name for n,t in tars.items()}},
            "devDependencies":{"@types/react":"19.3.4","@types/react-dom":"19.3.0"}}
def module_inventory(graph):
    require(len(graph["outputs"])==1,"one-output")
    return sorted(graph["inputs"])
def browser_case(out,consumer,browser,js,html,bankraw,approved_raw,source_raw,receipt):
    # All served WASM bytes come from actual installed regular package roles.
    wasmdir=consumer/"node_modules/solace-wasm-local-fixture";normal={name:read(wasmdir/"dist"/name) for name in P.ARTIFACTS}
    mismatch_root=out/"mismatch-installed-wasm";shutil.copytree(wasmdir,mismatch_root,symlinks=True);mismatch_path=mismatch_root/P.WASM_FILE
    orig=normal["generated/solace_wasm_bg.wasm"];changed=orig[:-1]+bytes([orig[-1]^1]);mismatch_path.write_bytes(changed)
    bad={name:read(mismatch_root/"dist"/name) for name in P.ARTIFACTS}
    require(set(bad)==set(normal) and [n for n in normal if normal[n]!=bad[n]]==["generated/solace_wasm_bg.wasm"] and len(changed)==len(orig),"single-mismatch-role")
    served={"/":(html,"text/html; charset=utf-8"),"/fixture.js":(js,"text/javascript; charset=utf-8"),"/bank.json":(bankraw,"application/json"),"/approved.json":(approved_raw,"application/json"),"/portable.json":(source_raw,"application/json")}
    for prefix,roles in (("/dist/",normal),("/mismatch/dist/",bad)):
        for name,b in roles.items():
            if name.endswith((".d.ts",".d.mts")):continue
            mime="application/wasm" if name.endswith(".wasm") else "application/json" if name.endswith(".json") else "text/javascript; charset=utf-8"
            served[prefix+name]=(b,mime)
    receipt["served"]={n:{**pin(raw),"mime":mime} for n,(raw,mime) in served.items()}
    receipt["mismatchedRole"]={"path":P.WASM_FILE,"original":pin(orig),"altered":pin(changed),"sameExtent":True,"oneByte":True}
    request_paths=[]
    class Handler(BaseHTTPRequestHandler):
        def log_message(self,*_):pass
        def do_GET(self):
            if self.path=="/favicon.ico":self.send_response(204);self.end_headers();return
            if self.path not in served:self.send_error(404);return
            data,mime=served[self.path];request_paths.append(self.path);self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(data)));self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(data)
    server=ThreadingHTTPServer(("127.0.0.1",0),Handler);threading.Thread(target=server.serve_forever,daemon=True).start()
    origin=f"http://127.0.0.1:{server.server_address[1]}";allowed={origin+n for n in served}|{origin+"/favicon.ico"}
    from playwright.sync_api import sync_playwright
    receipt["observations"]=[]
    try:
        with sync_playwright() as pw:
            b=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,args=["--enable-automation"],timeout=60000)
            try:
                argv=b.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(b.version=="156.0.8078.159" and not any("--no-sandbox" in v or "--disable-setuid-sandbox" in v for v in argv),"actual-sandbox")
                receipt.update({"actualStatus":"Fail","browserExecuted":True,"browserVersion":b.version,"sandboxActualArgsVerified":True})
                for mode in ("positive","missing","mismatch"):
                    context=b.new_context(viewport={"width":800,"height":520});requests=[];console=[];errors=[];before=len(request_paths)
                    context.route("**/*",lambda route:route.continue_() if route.request.url in allowed else route.abort())
                    page=context.new_page();page.on("request",lambda rq:requests.append(rq.url));page.on("pageerror",lambda e:errors.append(str(e)));page.on("console",lambda m:console.append({"type":m.type,"text":m.text}) if m.type in ("warning","error") else None)
                    row={"mode":mode};receipt["observations"].append(row)
                    try:
                        page.goto(origin,wait_until="load");page.wait_for_function("!!window.react004&&window.react004.observation().committed")
                        initial=page.evaluate("window.react004.observation()");row["hydratedBeforeHost"]=initial
                        require(initial["initialMarkup"]==initial["markup"]==receipt["server"]["markup"] and initial["status"]=="waiting" and initial["nativeCount"]==0 and initial["nativeLive"] is None and initial["ledger"]["hostLoaderCalls"]==0 and not initial["recoverable"],"actual-first-hydration-placeholder")
                        if mode=="positive":
                            page.evaluate("window.react004.initialize('positive')");page.wait_for_function("window.react004.observation().ledger.ready===1")
                            live=page.evaluate("window.react004.observation()");row["actualReady"]=live
                            require(live["nativeCount"]==1 and live["text"]=="ink" and live["editable"]=="false" and live["role"]=="textbox" and live["label"]=="Actual admitted document" and live["nativeLive"]==1 and live["sessionState"]==live["streamState"]=="ready","actual-installed-real-dom")
                            require(live["ledger"]=={"hostLoaderCalls":1,"nativeBindings":1,"nativeOpens":1,"captures":1,"adopts":1,"invokes":0,"subscriptions":1,"detaches":0,"closes":0,"teardowns":0,"ready":1},"actual-readonly-owner-ledger")
                            require(live["sourceWitness"]["raw"]=={"bytes":138,"sha256":"9f1e2677b57d66f71de8eb97cd01cccb93797e2c34d8efdb5e49593cf5b63cb9"},"actual-capture-pin")
                            page.evaluate("window.react004.unmount()");retired=page.evaluate("window.react004.observation()");row["afterReactUnmount"]=retired
                            require(retired["nativeCount"]==0 and retired["nativeLive"]==1 and retired["ledger"]["closes"]==retired["ledger"]["detaches"]==0,"react-unmount-not-host-close")
                            page.evaluate("window.react004.closeHost()");final=page.evaluate("window.react004.observation()")
                            require(final["nativeCount"]==final["nativeLive"]==0 and final["ledger"]["closes"]==final["ledger"]["detaches"]==final["ledger"]["teardowns"]==1 and final["ledger"]["invokes"]==0 and final["sessionState"]=="disposed","actual-host-cleanup")
                        else:
                            if mode=="missing":page.evaluate("window.react004.missing()")
                            else:page.evaluate("window.react004.initialize('mismatch')")
                            expected="missing-binding" if mode=="missing" else "incompatible-binding"
                            page.wait_for_function("s=>window.react004.observation().status===s",arg=expected)
                            refused=page.evaluate("window.react004.observation()");row["refused"]=refused
                            require(refused["nativeCount"]==0 and refused["nativeLive"] is None and refused["ledger"]["nativeBindings"]==refused["ledger"]["nativeOpens"]==refused["ledger"]["captures"]==refused["ledger"]["invokes"]==0 and refused["ledger"]["hostLoaderCalls"]==(0 if mode=="missing" else 1) and refused["initDiagnostic"]==(None if mode=="missing" else "artifact-mismatch"),"actual-disabled-refusal")
                            require("Editor unavailable:" in refused["markup"] and 'aria-disabled="true"' in refused["markup"],"actual-visible-unavailable")
                            page.evaluate("window.react004.unmount()");final=page.evaluate("window.react004.observation()")
                            require(final["nativeCount"]==0 and final["ledger"]["teardowns"]==0 and final["ledger"]["closes"]==0,"no-half-owner")
                        row["final"]=final
                        require(not final["recoverable"] and not console and not errors and all(u in allowed for u in requests),"local-clean-hydration")
                    finally:
                        row.update({"requestPaths":[urlsplit(u).path for u in requests],"servedPaths":request_paths[before:],"console":console,"pageErrors":errors});context.close()
                    observed=row["servedPaths"]
                    require(all(v==1 for v in Counter(observed).values()),"no-hidden-retry")
                    if mode=="missing":require(set(observed)=={"/","/fixture.js"},"missing-no-artifact-fetch")
                    if mode=="mismatch":require("/mismatch/dist/generated/solace_wasm_bg.wasm" in observed and not any(v.startswith("/dist/") for v in observed),"actual-mismatch-no-fallback")
            finally:b.close()
    finally:server.shutdown();server.server_close()
    require(all(read(wasmdir/"dist"/n)==v for n,v in normal.items()),"installed-normal-unchanged")
    require(all(read(mismatch_root/"dist"/n)==v for n,v in bad.items()),"installed-mismatch-unchanged")

def main():
    parser=argparse.ArgumentParser()
    for arg in ("bun-executable","node-executable","browser-executable","cache-dir","wasm-build-dir","sdk-tar","sdk-pack-receipt","sdk-source-dir","receipt-dir"):
        parser.add_argument("--"+arg,type=Path,required=True)
    a=parser.parse_args();out=a.receipt_dir.resolve();require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-receipt");out.mkdir()
    receipt={"schema":"solace.react004-private-ssr-hydration.v1","actualStatus":"Not run","browserExecuted":False,"scope":"Private detached local packed React entry; actual caller-owned existing SDK and ordinary ABI5 readonly capture only. No root workspace registration, public release, edit, IME, AT, device, performance or general framework claim.","steps":[]};stage="optimized-python-refused"
    try:
        require(__debug__,stage);stage="source-admission"
        bankraw=read(HERE/"independent-expectation-v1.json");require(pin(bankraw)["sha256"]==BANK_SHA,"exact-qa-bank");bank=json.loads(bankraw);receipt["admission"]=pin(bankraw)
        joinedraw=read(HERE/"joined-basis-v1.json");require(pin(joinedraw)["sha256"]==JOINED_SHA,"exact-current-joined-admission");joined=json.loads(joinedraw);receipt["joinedAdmission"]=pin(joinedraw)
        receipt["source"]=source_state(bank,joined);stage="tool-prerequisite"
        bun=a.bun_executable.resolve(strict=True);node=a.node_executable.resolve(strict=True);browser=a.browser_executable.resolve(strict=True);cache=a.cache_dir.resolve(strict=True)
        require(hfile(bun)["sha256"]==BUN_SHA and hfile(browser)["sha256"]==CHROMIUM_SHA and importlib.metadata.version("playwright")=="1.62.0","tool-pin")
        require(subprocess.check_output([bun,"--revision"]).decode().strip()=="1.5.0+9749a871a" and subprocess.check_output([node,"--version"]).decode().strip()=="v24.24.0","tool-version")
        receipt["tools"]={"bun":hfile(bun),"node":hfile(node),"nodeVersion":"v24.24.0","browser":hfile(browser),"playwright":"1.62.0"}
        stage="historical-artifacts"
        wasm_proof,approved,wasm_artifacts=actual_historical_producer(a.wasm_build_dir.resolve(strict=True),bank)
        sdk_proof,sdk_files=actual_historical_sdk(a.sdk_tar.resolve(strict=True),a.sdk_pack_receipt.resolve(strict=True),a.sdk_source_dir.resolve(strict=True))
        receipt["historicalWasm"]=wasm_proof;receipt["historicalSDK"]=sdk_proof
        pack=out/"pack";pack.mkdir();sdk_tar=pack/"solace-sdk-0.0.0.tgz";sdk_tar.write_bytes(read(a.sdk_tar))
        cache_record,post_cache=copied_cache(cache,out/"cache");receipt["copiedCache"]=cache_record
        home=out/"home";home.mkdir();env={"HOME":str(home),"XDG_CACHE_HOME":str(home),"BUN_INSTALL_CACHE_DIR":str(out/"cache"),"PATH":str(bun.parent)+os.pathsep+str(node.parent)+":/usr/bin:/bin","LANG":"C.UTF-8","LC_ALL":"C.UTF-8","CI":"1","NODE_ENV":"production"}
        def run(name,args,cwd,expected=0):
            raw=subprocess.run([str(x) for x in args],cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
            log=out/(name+".log");log.write_bytes(raw.stdout);receipt["steps"].append({"id":name,"exitCode":raw.returncode,"log":pin(raw.stdout)})
            require(raw.returncode==expected,name+"-exit");return raw.stdout
        def parse_lock(path):
            raw=subprocess.check_output([bun,"-e",'console.log(JSON.stringify(Bun.JSONC.parse(await Bun.file(process.argv[1]).text())))',path],cwd=ROOT,env=env,timeout=20);return json.loads(raw)
        accepted=parse_lock(ROOT/"bun.lock");require(NAMES<=set(accepted["packages"]),"accepted-registry-lock")
        registry={n:accepted["packages"][n] for n in sorted(NAMES)}
        stage="external-compiler"
        compiler=out/"compiler";compiler.mkdir();meta=root_manifest("solace-react004-private-compiler",{"solace-sdk":sdk_tar});write(compiler/"package.json",meta)
        local_row=["solace-sdk@../pack/"+sdk_tar.name,{},"sha512-"+base64.b64encode(hashlib.sha512(read(sdk_tar)).digest()).decode()]
        projection={"lockfileVersion":2,"configVersion":1,"workspaces":{"":{k:meta[k] for k in ("name","dependencies","devDependencies")}},"packages":{**registry,"solace-sdk":local_row}}
        lock=encoded(projection);(compiler/"bun.lock").write_bytes(lock)
        run("source-compiler-install",[bun,"install","--frozen-lockfile","--offline","--ignore-scripts","--linker=hoisted"],compiler)
        require(read(compiler/"bun.lock")==lock and parse_lock(compiler/"bun.lock")["packages"]==projection["packages"],"compiler-frozen-rows")
        receipt["compilerRegistry"]=R.registry_tree(compiler,out/"cache")
        P.verify_tree(compiler/"node_modules/solace-sdk",P.expected_installed(sdk_files,read(sdk_tar)))
        mirror={}
        for path in SOURCE_FILES:
            raw=read(ROOT/path);data=raw
            if path in MIRROR:
                require(raw.count(OLD)==1,"exact-sdk-specifier");data=raw.replace(OLD,NEW,1)
                require(data.replace(NEW,OLD,1)==raw,"sdk-specifier-only")
            target=compiler/path;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
            mirror[path]={"original":pin(raw),"staged":pin(data),"sdkSpecifierReplacement":path in MIRROR}
        receipt["sourceMirror"]=mirror
        config={"compilerOptions":{"target":"ESNext","module":"Preserve","moduleResolution":"bundler","lib":["ESNext","DOM","DOM.Iterable"],"types":[],"jsx":"react-jsx","strict":True,"noEmit":True,"noUncheckedIndexedAccess":True,"skipLibCheck":False},"include":list(SOURCE_FILES)}
        write(compiler/"tsconfig.json",config)
        stage="actual-private-react-build";run("source-strict",[bun,"check","--no-script","-p","tsconfig.json"],compiler)
        built=out/"react-build";graph=out/"react-metafile.json"
        run("react-build",[bun,"build","packages/react/src/ssr-entry.ts","--format=esm","--target=browser","--packages=external","--dts","--outdir="+str(built),"--metafile="+str(graph)],compiler)
        metadata=json.loads(read(graph));require(set(module_inventory(metadata))==set(SOURCE_FILES),"exact-react-source-graph")
        externals={x["path"] for v in metadata["inputs"].values() for x in v["imports"] if x.get("external")}
        require(externals=={"react","react/jsx-runtime","solace-sdk"},"exact-external-react-sdk")
        actual_outputs={p.relative_to(built).as_posix() for p in built.rglob("*") if p.is_file()}
        required={n[5:] for n in PUBLIC_ROLES};require(actual_outputs==required|PRIVATE_DECLS or actual_outputs==required|PRIVATE_DECLS|{"ssr-entry.aot.ts"},"closed-compiler-output")
        raw_js=read(built/"ssr-entry.js");require(b'from "solace-sdk"' in raw_js and b'from "react"' in raw_js and b"WebAssembly" not in raw_js and b"initializeExchange" not in raw_js,"react-artifact-scope")
        root_types=read(built/"ssr-entry.d.ts");public_types=read(built/"hydrated-surface.d.ts");require(b'from "./hydrated-surface.js"' in root_types and b'from "solace-sdk"' in public_types and b'../../' not in root_types+public_types,"closed-public-declarations")
        receipt["reactBuild"]={"metafile":hfile(graph),"inputs":module_inventory(metadata),"externalImports":sorted(externals),"compilerOnlyRoles":sorted(actual_outputs-required),"generatedRoles":{p:hfile(built/p) for p in sorted(actual_outputs)}}
        manifest_raw=read(ROOT/"packages/react/packaging/manifest-v1.json")
        require(json.loads(manifest_raw)["files"]==list(PUBLIC_ROLES),"private-manifest-roles")
        react_files={"package.json":manifest_raw,**{n:read(built/n[5:]) for n in PUBLIC_ROLES}}
        wasm_files=P.expected_package(wasm_artifacts)
        for label,name,files in (("react","solace-react",react_files),("wasm",P.PACKAGE_NAME,wasm_files)):
            staged=out/(label+"-stage");stage_tree(staged,files)
            run(label+"-pack",[bun,"pm","pack","--ignore-scripts","--destination",pack],staged)
            tar=pack/(name+"-0.0.0.tgz");roles=P.verify_tarball(tar,files);P.verify_tree(staged,files)
            receipt[label+"Archive"]={**hfile(tar),"roles":roles}
        stage="fresh-external-frozen-consumer"
        tars={"solace-sdk":sdk_tar,"solace-react":pack/"solace-react-0.0.0.tgz",P.PACKAGE_NAME:pack/(P.PACKAGE_NAME+"-0.0.0.tgz")}
        consumer_meta=root_manifest("solace-react004-independent-consumer",tars)
        files={**{"solace-sdk":sdk_files,"solace-react":react_files},P.PACKAGE_NAME:wasm_files};initial_lock=None;installs={}
        for mode in ("seed","frozen"):
            consumer=out/("consumer-"+mode);consumer.mkdir();write(consumer/"package.json",consumer_meta)
            if initial_lock is None:
                # The six approved registry rows and three exact local tar rows
                # are complete before any installer entry. No registry resolution.
                local_rows={}
                for name,tar in tars.items():
                    peers=json.loads(files[name]["package.json"]).get("peerDependencies")
                    metadata={"peerDependencies":peers} if peers else {}
                    integrity="sha512-"+base64.b64encode(hashlib.sha512(read(tar)).digest()).decode()
                    local_rows[name]=[name+"@../pack/"+tar.name,metadata,integrity]
                seed_projection={"lockfileVersion":2,"configVersion":1,"workspaces":{"":{k:consumer_meta[k] for k in ("name","dependencies","devDependencies")}},"packages":{**registry,**local_rows}}
                initial_lock=encoded(seed_projection)
            (consumer/"bun.lock").write_bytes(initial_lock)
            args=[bun,"install","--offline","--frozen-lockfile","--ignore-scripts","--linker=hoisted"]
            run("consumer-"+mode+"-install",args,consumer)
            lockraw=read(consumer/"bun.lock");actual=parse_lock(consumer/"bun.lock")
            require(set(actual["packages"])==NAMES|set(tars) and all(actual["packages"][n]==registry[n] for n in NAMES),"exact-consumer-registry-rows")
            require(lockraw==initial_lock and actual["packages"]==seed_projection["packages"],"frozen-lock-drift")
            require(json.loads(read(consumer/"package.json"))==consumer_meta and b"workspace:" not in lockraw,"consumer-local-lock")
            local={}
            for name,tar in tars.items():
                integrity="sha512-"+base64.b64encode(hashlib.sha512(read(tar)).digest()).decode()
                entry=actual["packages"][name];require(entry[0]==name+"@../pack/"+tar.name and entry[-1]==integrity,"local-tar-identity")
                local[name]=P.verify_tree(consumer/"node_modules"/name,P.expected_installed(files[name],read(tar)))
            installs[mode]={"lock":pin(lockraw),"packageManifest":hfile(consumer/"package.json"),"registry":R.registry_tree(consumer,out/"cache"),"packages":local}
        receipt["consumerInstalls"]=installs;require(installs["seed"]==installs["frozen"],"two-exact-installs")
        consumer=out/"consumer-frozen"
        for name in ("node-ssr.mjs","consumer-browser.tsx","consumer-types.tsx","consumer-negative.tsx","private-negative.ts"):
            (consumer/name).write_bytes(read(HERE/name))
        def cfg(name,paths):
            write(consumer/name,{**config,"include":paths})
        cfg("tsconfig.positive.json",["consumer-browser.tsx","consumer-types.tsx"]);cfg("tsconfig.negative.json",["consumer-negative.tsx","private-negative.ts"])
        stage="installed-type-check";run("installed-strict",[bun,"check","--no-script","-p","tsconfig.positive.json"],consumer)
        negative=run("installed-type-negative",[bun,"check","--no-script","-p","tsconfig.negative.json"],consumer,1)
        typed=re.findall(rb"^(consumer-negative\.tsx|private-negative\.ts)\((\d+),\d+\): error (TS\d+):",negative,re.MULTILINE)
        expected=[(b"consumer-negative.tsx",b"2",b"TS2322"),(b"consumer-negative.tsx",b"3",b"TS2322"),
                  (b"consumer-negative.tsx",b"4",b"TS2322"),(b"consumer-negative.tsx",b"5",b"TS2559"),
                  (b"private-negative.ts",b"1",b"TS2305"),(b"private-negative.ts",b"2",b"TS2305"),(b"private-negative.ts",b"3",b"TS2307")]
        require(typed==expected and b"Found 7 errors in 2 files" in negative,"typed-refusals")
        receipt["typedRefusals"]=[{"file":f.decode(),"line":int(n),"code":c.decode()} for f,n,c in typed]
        stage="installed-node-server";calibration=json.loads(run("node-watchpoint-calibration",[node,"node-ssr.mjs","calibrate"],consumer));server=json.loads(run("node-installed-ssr",[node,"node-ssr.mjs"],consumer))
        require(calibration["restored"] and len(calibration["actualAttempts"])==12 and not calibration["adapterLoaded"] and server["restored"] and server["hostGlobalsObserved"]==[] and server["exactRenderCount"]==5,"actual-node-watchpoint")
        receipt["calibration"]=calibration;receipt["server"]=server
        resolver=r'''import {fileURLToPath} from "node:url";for(const n of ["solace-react","solace-sdk","solace-wasm-local-fixture"]){console.log(n,fileURLToPath(import.meta.resolve(n)).split("/node_modules/").at(-1));}for(const n of ["solace-react/dist/ssr-entry.js","solace-sdk/dist/index.js","solace-wasm-local-fixture/dist/solace-bootstrap.mjs"]){try{await import(n);throw Error("private-subpath-accepted")}catch(e){if(e.code!=="ERR_PACKAGE_PATH_NOT_EXPORTED")throw e;console.log(n,e.code);}}'''
        resolver_text=run("node-installed-resolver",[node,"--input-type=module","-e",resolver],consumer).decode()
        require(resolver_text.count("ERR_PACKAGE_PATH_NOT_EXPORTED")==3 and "solace-wasm-local-fixture/dist/solace-bootstrap.mjs" in resolver_text,"actual-private-resolver")
        receipt["resolver"]=resolver_text.splitlines()
        stage="actual-installed-browser-build";browser_js=out/"fixture.js";browser_meta=out/"browser-metafile.json"
        run("browser-build",[bun,"build","consumer-browser.tsx","--target=browser","--format=esm","--production","--outfile="+str(browser_js),"--metafile="+str(browser_meta)],consumer)
        bgraph=json.loads(read(browser_meta));names=module_inventory(bgraph)
        require("node_modules/solace-react/dist/ssr-entry.js" in names and "node_modules/solace-sdk/dist/index.js" in names and sum("solace-sdk/" in name for name in names)==1 and not any("packages/" in n or "solace-wasm-local-fixture/" in n for n in names) and next(iter(bgraph["outputs"].values()))["imports"]==[],"installed-browser-single-sdk")
        receipt["browserArtifact"]={"js":hfile(browser_js),"metafile":hfile(browser_meta),"inputs":names}
        html=(f'<!doctype html><html lang="en"><meta charset="utf-8"><title>Original React SSR host</title><body><div id="root">{server["markup"]}</div><script type="module" src="/fixture.js"></script></body></html>').encode()
        (out/"server.html").write_bytes(html);receipt["serverHtml"]=pin(html)
        stage="actual-local-installed-hydration";browser_case(out,consumer,browser,read(browser_js),html,bankraw,read(a.wasm_build_dir/"approved-build-candidate.json"),read(ROOT/"tests/fixtures/wasm/handles-v1/A-ink.json"),receipt)
        for name,tar in tars.items():require(P.verify_tree(consumer/"node_modules"/name,P.expected_installed(files[name],read(tar)))==installs["frozen"]["packages"][name],"installed-consumer-after-drift")
        require(read(consumer/"bun.lock")==initial_lock and R.registry_tree(consumer,out/"cache")==installs["frozen"]["registry"],"installed-after-lock")
        receipt["cacheAfter"]=post_cache(tars,files);require(receipt["cacheAfter"]["originalRegistryIdentity"]==cache_record,"registry-cache-drift")
        require(source_state(bank,joined)==receipt["source"],"source-after-drift");receipt["sourceUnchanged"]=True;receipt["actualStatus"]="Pass"
    except Exception as e:
        receipt.update({"failureStage":stage,"failureCode":str(e) if isinstance(e,ValueError) and len(str(e))<100 and "\n" not in str(e) else type(e).__name__})
        print(f"{stage}: {e}")
    finally:write(out/"receipt.json",receipt)
    print("REACT-004 actual qualification: "+receipt["actualStatus"])
    if receipt["actualStatus"]!="Pass":raise SystemExit(1)
if __name__=="__main__":main()
