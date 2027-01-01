#!/usr/bin/env python3
"""Corrected observation only: verify sealed original package and bundle before/after."""
import argparse
import importlib.metadata
import json
from pathlib import Path
import subprocess
import sys
from browser import run_browser
from policy import admit_versions,audit_graph
from run_no_agent import ACCEPTED,TREE,BANK_SHA,BROWSER_SHA,BROWSER_VERSION,VENDOR_VERSIONS

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
FIRST={"bytes":102096,"sha256":"323db6873a1aed0cb8d32b40e93c15d3309bb5dd38d8b9e4852e1f259c9819cc"}
FIRST_PARTIAL={"bytes":3180,"sha256":"06f7ce77ed1a53a091f79938fd241d8169d329be7e75acdc9d089657a7f7cb93"}

def git_at(root,*args):return subprocess.check_output(["git","-C",str(root),*args],timeout=20)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("producer-root","prior-receipt-dir","bun-executable","browser-executable","cache-dir","receipt-dir"):
        p.add_argument("--"+name,type=Path,required=True)
    a=p.parse_args();out=a.receipt_dir.resolve()
    if out.exists() or out.is_relative_to(ROOT):raise ValueError("fresh-external-receipt-dir")
    out.mkdir();logs=out/"logs";logs.mkdir()
    steps=[]
    receipt={"schema":"solace.agent001.corrected-browser-only.v1","actualStatus":"Not run","browserExecuted":False,"steps":steps}
    code=4
    try:
        producer=a.producer_root.resolve(strict=True);first=a.prior_receipt_dir.resolve(strict=True)
        sys.path.insert(0,str(producer/"packages/ui/scripts"))
        from package_build import (ROOT as OWNER_ROOT,load_admission,source_state,inventory,file_digest,exact_registry_installs,
            vendor_pins,scan_js_imports,verify_compiler_after,BUN_SHA)
        from package_stage import require,pin,manifest_bytes
        from pack_roles import read,scan,verify_archive,verify_installed
        oldraw=read(first/"receipt.json");old=json.loads(oldraw)
        require(pin(oldraw)==FIRST and pin(read(first/"browser-partial.json"))==FIRST_PARTIAL,"actual-prior-fail-identity")
        require(old["actualStatus"]=="Fail" and old["failure"]=={"type":"BoundaryRefusal","message":"actual-theme-tokens"} and old["browserExecuted"] is True,"actual-prior-failure")
        require(OWNER_ROOT==producer and git_at(producer,"rev-parse","HEAD").decode().strip()==ACCEPTED
                and git_at(producer,"rev-parse","HEAD^{tree}").decode().strip()==TREE,"accepted-producer")
        require(not git_at(ROOT,"status","--porcelain=v1","--untracked-files=all"),"clean-corrected-source")
        require(not git_at(ROOT,"diff","--name-only",ACCEPTED,"HEAD","--","packages/ui","bun.lock","package.json"),"shared-input-drift")
        require(pin(read(HERE/"expectations.json"))=={"bytes":29861,"sha256":BANK_SHA},"exact-independent-bank")
        bank=json.loads(read(HERE/"expectations.json"))
        for name,wanted in old["consumerSource"]["procedurePins"].items():
            if name not in {"browser.py","test_policy.py"}:
                require(pin(read(HERE/name))==wanted,"original-measured-procedure:"+name)
        original_revision=old["consumerSource"]["revision"]
        current_changes=set(git_at(ROOT,"diff","--name-only",original_revision,"HEAD").decode().splitlines())
        require(current_changes=={f"tests/consumers/agent-ui-boundary/{n}" for n in ("browser.py","test_policy.py","replay_browser.py")},"correction-scope")
        before=source_state(load_admission());require(before==old["producerSource"],"producer-unchanged")
        bun=a.bun_executable.resolve(strict=True);browser=a.browser_executable.resolve(strict=True);cache=a.cache_dir.resolve(strict=True)
        require(file_digest(bun)["sha256"]==BUN_SHA and file_digest(browser)["sha256"]==BROWSER_SHA,"tool-binary-pin")
        require(importlib.metadata.version("playwright")=="1.62.0","playwright-pin")
        initial=inventory(cache);require(pin(manifest_bytes(initial))==load_admission()["cacheInventory"],"approved-original-cache")
        env={"HOME":str(first/"home"),"PATH":str(bun.parent)+":/usr/bin:/bin",
             "BUN_INSTALL_CACHE_DIR":str(first/"home/cache"),"LANG":"C.UTF-8","LC_ALL":"C.UTF-8","TZ":"UTC","NODE_ENV":"production"}
        files=scan(first/"artifact-one");tarpath=first/"pack-one/solace-ui-0.0.0.tgz";tar=read(tarpath)
        require(verify_archive(tarpath,files)==old["artifact"]["archive"],"actual-prior-archive")
        require({k:pin(v) for k,v in files.items()}==old["artifact"]["regularRoles"],"actual-prior-artifact-roles")
        seed=first/"consumer-seed";host=first/"consumer"
        def installs():
            require(pin(read(seed/"bun.lock"))==old["install"]["lock"]==pin(read(host/"bun.lock")),"sealed-consumer-lock")
            require(verify_installed(seed/"node_modules/solace-ui",files,tar)==old["install"]["seed"]
                and verify_installed(host/"node_modules/solace-ui",files,tar)==old["install"]["frozen"],"sealed-installed-roles")
            require(exact_registry_installs((seed,host),env)==old["install"]["registryTrees"]
                    and vendor_pins(host,load_admission())==old["install"]["vendor"],"sealed-registry-roles")
            require(admit_versions(host,VENDOR_VERSIONS)==old["installedVersions"],"sealed-version-admission")
            require(pin(read(host/"host.tsx"))==old["consumerSource"]["procedurePins"]["host.tsx"]
                    and pin(read(host/"host.html"))==old["consumerSource"]["procedurePins"]["host.html"],"sealed-host-source")
        installs()
        bundle=first/"bundle-ordinary"
        def bundle_state():
            require(pin(read(bundle/"metafile.json"))==old["ordinaryGraph"]["metafile"],"sealed-no-agent-graph")
            js=read(bundle/"host.js");css=read(bundle/"host.css")
            require({"host.js":pin(js),"host.css":pin(css)}==old["ordinaryGraph"]["outputs"],"sealed-bundle-roles")
            return js,css
        js,css=bundle_state();graph=json.loads(read(bundle/"metafile.json"))
        emitted=scan_js_imports(bun,bundle/"host.js",host,env,logs,steps,"actual-rescan-sealed-js")
        require(emitted==old["ordinaryGraph"]["actualEmittedImports"]
                and audit_graph(graph,emitted,"host.tsx")==old["ordinaryGraph"]["audit"],"actual-sealed-graph-audit")
        roots={role:first/"compiler"/role for role in ("token","web")}
        verify_compiler_after(roots,old["compiler"],env)
        receipt.update(scope="Browser-only corrected strict RGB notation comparison. Exact prior producer, installed archive, graph and bundle unchanged; no rebuild/reinstall or reattribution of original Fail.",
            priorFail=FIRST,priorPartial=FIRST_PARTIAL,producerSource=before,
            browserProcedure={"revision":git_at(ROOT,"rev-parse","HEAD").decode().strip(),"tree":git_at(ROOT,"rev-parse","HEAD^{tree}").decode().strip(),"pins":{name:pin(read(HERE/name)) for name in ("browser.py","test_policy.py","replay_browser.py","policy.py","expectations.json","host.html","host.tsx")}},
            reusedArtifact=old["artifact"]["archive"],reusedNoAgentGraph=old["ordinaryGraph"],reusedConsumerLock=old["install"]["lock"],
            reusedRefusals={"version":old["versionRefusal"],"graph":old["graphRefusals"],"absent":old["actualOptionalAbsent"]})
        code=1
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            actual=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
            try:
                argv=actual.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(actual.version==BROWSER_VERSION and not any("--no-sandbox" in v or "--disable-setuid-sandbox" in v for v in argv),"actual-browser-sandbox")
                receipt.update(browserExecuted=True,browserVersion=actual.version,sandboxVerified=True)
                assets={"/host.html":(read(host/"host.html"),"text/html; charset=utf-8"),
                        "/host.js":(js,"text/javascript; charset=utf-8"),"/host.css":(css,"text/css; charset=utf-8")}
                receipt["browser"]=run_browser(actual,assets,bank,out,pin)
            finally:actual.close()
        installs();bundle_state();verify_compiler_after(roots,old["compiler"],env)
        require(source_state(load_admission())==before and inventory(cache)==initial and not git_at(ROOT,"status","--porcelain=v1","--untracked-files=all"),"actual-postflight")
        receipt["actualStatus"]="Pass";code=0
    except Exception as error:
        receipt["actualStatus"]="Not run" if code==4 else "Fail";receipt["failure"]={"type":type(error).__name__,"message":str(error)[:300]}
    finally:
        (out/"receipt.json").write_text(json.dumps(receipt,sort_keys=True,indent=2)+"\n")
        print(receipt["actualStatus"],receipt.get("failure",{}))
    return code

if __name__=="__main__":raise SystemExit(main())
