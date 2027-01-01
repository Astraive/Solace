#!/usr/bin/env python3
"""Fresh accepted private UI producer and distinct installed no-agent consumer."""
import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path
import shutil
import subprocess
import sys
from browser import run_browser
from policy import BoundaryRefusal, admit_versions, audit_graph

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION="156.0.8078.159"
BANK_SHA="36da5e365bf83f682124b305c1a4c2c6177ea7c2f1f871669fded43e9af9fcfb"
ACCEPTED="2582f659b07e613611c82dc50c8eb3bdd21c17a2"
TREE="7e16ac101168effa2562fb237230a633acb5da29"
FILES=("host.tsx","host.html","agent-leak.ts","ai-leak.ts","json-render-leak.ts","optional-absent.mjs")
VENDOR_VERSIONS={"@ui-sdk/core":"0.1.0-beta.26","@ui-sdk/react":"0.1.0-beta.26","react":"19.3.1","react-dom":"19.3.1"}

def git_at(root,*args):
    return subprocess.check_output(["git","-C",str(root),*args],timeout=20)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--producer-root",required=True,type=Path)
    p.add_argument("--bun-executable",required=True,type=Path)
    p.add_argument("--browser-executable",required=True,type=Path)
    p.add_argument("--cache-dir",required=True,type=Path)
    p.add_argument("--receipt-dir",required=True,type=Path)
    a=p.parse_args()
    out=a.receipt_dir.resolve()
    if out.exists() or out.is_relative_to(ROOT):raise ValueError("fresh-external-receipt-directory")
    out.mkdir();logs=out/"logs";logs.mkdir()
    steps=[]
    receipt={"schema":"solace.agent001.actual-no-agent-boundary.v1","actualStatus":"Not run","scope":"Current accepted ordinary UI package + distinct no-agent synthetic web target; optional AI/json-render metadata only; no native/engine/model/provider.","browserExecuted":False,"steps":steps}
    code=4
    try:
        producer=a.producer_root.resolve(strict=True)
        if producer==ROOT:raise BoundaryRefusal("producer-source-must-be-exact-accepted")
        sys.path.insert(0,str(producer/"packages/ui/scripts"))
        from package_build import (ROOT as OWNER_ROOT, load_admission,source_state,compiler_environment,data_lock,admitted_artifact_manifest,
            prepare_compiler,build_artifact,verify_compiler_after,inventory,verify_lock_rows,exact_registry_installs,vendor_pins,
            scan_js_imports,run,write,file_digest)
        from package_stage import (PACKAGE,DEV,CSS,project_external_lock,exact_projected_lock_bytes,manifest_bytes,pin,require)
        from pack_roles import read,verify_installed,scan
        require(OWNER_ROOT==producer and __debug__,"exact-owner-guard")
        require(not git_at(ROOT,"status","--porcelain=v1","--untracked-files=all"),"dirty-consumer-procedure")
        bank_raw=read(HERE/"expectations.json")
        require(hashlib.sha256(bank_raw).hexdigest()==BANK_SHA and len(bank_raw)==29861,"independent-bank")
        bank=json.loads(bank_raw)
        require(bank["acceptedBasis"]["revision"]==ACCEPTED and bank["acceptedBasis"]["tree"]==TREE,"exact-accepted-basis")
        require(git_at(producer,"rev-parse","HEAD").decode().strip()==ACCEPTED
                and git_at(producer,"rev-parse","HEAD^{tree}").decode().strip()==TREE,"exact-producer-source")
        for path,wanted in bank["acceptedBasis"]["pins"].items():
            require(pin(read(producer/path))==wanted and git_at(producer,"show",ACCEPTED+":"+path)==read(producer/path),"accepted-source-pin:"+path)
        relevant=git_at(ROOT,"diff","--name-only",ACCEPTED,"HEAD","--","packages/ui","bun.lock","package.json")
        require(not relevant,"shared-input-drift")
        receipt["consumerSource"]={"revision":git_at(ROOT,"rev-parse","HEAD").decode().strip(),"tree":git_at(ROOT,"rev-parse","HEAD^{tree}").decode().strip(),
            "procedurePins":{f.name:pin(read(f)) for f in sorted(HERE.iterdir()) if f.is_file()},
            "acceptedBasis":bank["acceptedBasis"]}
        receipt["optionalCandidateMetadata"]=pin(read(HERE/"upstream-candidates.json"))
        before=source_state(load_admission())
        receipt["producerSource"]=before
        bun=a.bun_executable.resolve(strict=True);cache=a.cache_dir.resolve(strict=True);browser=a.browser_executable.resolve(strict=True)
        require(file_digest(browser)["sha256"]==BROWSER_SHA,"wrong-browser-binary")
        require(importlib.metadata.version("playwright")=="1.62.0","wrong-playwright-version")
        admission=load_admission()
        env,initial=compiler_environment(bun,cache,out,logs,steps,admission)
        accepted=data_lock(bun,producer,env,logs,steps,"accepted-lock-readback")
        manifest=admitted_artifact_manifest(admission)
        code=1
        roots,compiler=prepare_compiler(bun,out,env,logs,steps,admission,accepted)
        built=build_artifact(bun,roots,out,env,logs,steps,"one",admission,manifest)
        verify_compiler_after(roots,compiler,env)
        receipt["compiler"]=compiler
        receipt["artifact"]={"archive":built["archive"],"manifest":pin(built["files"]["package.json"]),
            "regularRoles":{path:pin(raw) for path,raw in built["files"].items()},"producerGraphs":built["producer"]}
        require(len(built["files"])==45 and len(manifest["exports"])==17,"accepted-artifact-scope")
        require(pin(read(built["tar"]))==bank["historicalActualTooltipPackage"]["archive"],"same-admitted-artifact-bytes")
        tar=read(built["tar"])
        cm={"name":"solace-agent001-private-no-agent-host","version":"0.0.0","private":True,"type":"module","dependencies":
            {PACKAGE:"file:../pack-one/"+built["tar"].name,"react":DEV["react"],"react-dom":DEV["react-dom"]},
            "devDependencies":{"@types/react":DEV["@types/react"],"@types/react-dom":DEV["@types/react-dom"]}}
        projection=project_external_lock(accepted,cm,tar)
        lock=exact_projected_lock_bytes(projection,read(producer/"bun.lock"))
        seed=out/"consumer-seed";host=out/"consumer"
        for d in (seed,host):
            d.mkdir();write(d/"package.json",cm);(d/"bun.lock").write_bytes(lock)
            for f in FILES:(d/f).write_bytes(read(HERE/f))
            # Reuse only the accepted direct public role resolution procedure.
            (d/"runtime-public.mjs").write_bytes(read(producer/"tests/consumers/ui-only/runtime-public.mjs"))
        for d,lab in ((seed,"seed"),(host,"frozen")):
            run([bun,"install","--offline","--ignore-scripts","--linker=hoisted","--frozen-lockfile"],d,env,logs,steps,"consumer-"+lab+"-frozen")
            require(read(d/"bun.lock")==lock,"consumer-lock-drift")
        registry=verify_lock_rows(data_lock(bun,host,env,logs,steps,"consumer-lock-readback"),accepted,PACKAGE)
        def install_state():
            return {"seed":verify_installed(seed/"node_modules"/PACKAGE,built["files"],tar),
                "frozen":verify_installed(host/"node_modules"/PACKAGE,built["files"],tar),
                "registryTrees":exact_registry_installs((seed,host),env),
                "vendor":vendor_pins(host,admission),"lock":pin(lock),"registryIntegrity":registry}
        installed=install_state();receipt["install"]=installed
        receipt["installedVersions"]=admit_versions(host,VENDOR_VERSIONS)
        # Actual negative copies only; no alternate package resolution.
        drift=out/"version-drift";shutil.copytree(host,drift,symlinks=True)
        metadata=(drift/"node_modules/@ui-sdk/react/package.json").resolve(strict=True)
        require(metadata.is_relative_to(drift),"version-copy-escape")
        raw=read(metadata);v=json.loads(raw);require(v["version"]=="0.1.0-beta.26","exact-version-before")
        v["version"]="0.1.0-beta.25";write(metadata,v)
        refused=None
        try:admit_versions(drift,VENDOR_VERSIONS)
        except BoundaryRefusal as b:refused=str(b)
        require(refused=="version-mismatch:@ui-sdk/react","actual-version-refusal")
        receipt["versionRefusal"]={"before":pin(raw),"after":pin(read(metadata)),"refusal":refused,"browserExecuted":False,"hostCalls":0,"scope":"Synthetic copied metadata only, not actual downgraded runtime"}
        require(admit_versions(host,VENDOR_VERSIONS)==receipt["installedVersions"],"original-version-drift")
        raw_public,_=run([bun,"runtime-public.mjs"],host,env,logs,steps,"actual-installed-entry-loads")
        public=json.loads(raw_public)
        require(len(public["js"])==9 and len(public["css"])==8,"direct-entry-inventory")
        for name,row in public["js"].items():
            path=manifest["exports"]["./"+name]["import"][2:]
            require(row["entry"]=="node_modules/solace-ui/"+path and bool(row["exports"]),"actual-js-entry")
        for name,row in public["css"].items():
            path=manifest["exports"]["./"+name]["import"][2:]
            require(row=={"entry":"node_modules/solace-ui/"+path,"pin":pin(built["files"][path])},"actual-css-entry")
        receipt["installedEntryLoads"]=public
        absent,_=run([bun,"optional-absent.mjs"],host,env,logs,steps,"actual-optional-absent")
        receipt["actualOptionalAbsent"]=json.loads(absent)
        require(len(receipt["actualOptionalAbsent"])==4,"actual-absent-packages")
        def bundle(name,entry,external=False):
            output=out/("bundle-"+name);output.mkdir()
            command=[bun,"build",entry,"--format=esm","--target=browser","--minify","--outdir="+str(output),"--metafile="+str(output/"metafile.json")]
            if external:command.append("--packages=external")
            run(command,host,env,logs,steps,"actual-bundle-"+name)
            metafile=json.loads(read(output/"metafile.json"))
            js_files=list(output.glob("*.js"));require(len(js_files)==1,"bundle-js-role")
            emitted=scan_js_imports(bun,js_files[0],host,env,logs,steps,"actual-import-scan-"+name)
            files={p.name:read(p) for p in output.iterdir() if p.is_file() and p.name!="metafile.json"}
            return metafile,emitted,files,{"metafile":pin(read(output/"metafile.json")),"actualEmittedImports":emitted,"outputs":{k:pin(raw) for k,raw in files.items()}}
        negatives={}
        for name,entry in (("agent","agent-leak.ts"),("ai","ai-leak.ts"),("json-render","json-render-leak.ts")):
            graph,emitted,files,evidence=bundle(name,entry,True)
            require(emitted and any("agent" in r["path"] if name=="agent" else "ai" in r["path"] if name=="ai" else "json-render" in r["path"] for r in emitted),"actual-forbidden-emitted-import")
            refused=None
            try:audit_graph(graph,emitted,entry)
            except BoundaryRefusal as b:refused=str(b)
            require(refused=="forbidden-runtime-import","actual-forbidden-graph-refusal")
            negatives[name]=evidence|{"refusal":refused,"browserExecuted":False,"hostCalls":0}
        receipt["graphRefusals"]=negatives
        graph,emitted,files,evidence=bundle("ordinary","host.tsx")
        receipt["ordinaryGraph"]=evidence|{"audit":audit_graph(graph,emitted,"host.tsx")}
        require(set(files)=={"host.js","host.css"},"exact-local-bundle-roles")
        require(source_state(admission)==before and inventory(cache)==initial,"producer-source-or-cache-drift")
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            actual=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
            try:
                argv=actual.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(actual.version==BROWSER_VERSION and not any("--no-sandbox" in v or "--disable-setuid-sandbox" in v for v in argv),"actual-browser-sandbox")
                receipt["browserExecuted"]=True;receipt["browserVersion"]=actual.version;receipt["sandboxVerified"]=True
                assets={"/host.html":(read(HERE/"host.html"),"text/html; charset=utf-8"),
                        "/host.js":(files["host.js"],"text/javascript; charset=utf-8"),"/host.css":(files["host.css"],"text/css; charset=utf-8")}
                receipt["browser"]=run_browser(actual,assets,bank,out,pin)
            finally:actual.close()
        verify_compiler_after(roots,compiler,env)
        require(install_state()==installed and admit_versions(host,VENDOR_VERSIONS)==receipt["installedVersions"],"postflight-installed-drift")
        require(source_state(admission)==before and inventory(cache)==initial
                and not git_at(ROOT,"status","--porcelain=v1","--untracked-files=all"),"postflight-source-or-cache-drift")
        receipt["actualStatus"]="Pass";code=0
    except Exception as error:
        receipt["actualStatus"]="Not run" if code==4 else "Fail"
        receipt["failure"]={"type":type(error).__name__,"message":str(error)[:300]}
    finally:
        (out/"receipt.json").write_text(json.dumps(receipt,sort_keys=True,indent=2)+"\n")
        print(receipt["actualStatus"],receipt.get("failure",{}))
    return code

if __name__=="__main__":raise SystemExit(main())
