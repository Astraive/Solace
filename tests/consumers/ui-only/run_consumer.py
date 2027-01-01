#!/usr/bin/env python3
"""Actual current local packed UI consumer, separate from owner build.

The original staged bank remains unchanged, and current source/expanded
roles are independently admitted. No registry publish or product editor
authority. All consumer output lives in a fresh external directory.
"""
import argparse
import importlib.metadata
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
sys.path.insert(0, str(ROOT/"packages/ui/scripts"))
from package_stage import (ENTRIES,CSS,VENDOR,PEER,DEV,PACKAGE,VERSION,Refusal,require,pin,
                           manifest_bytes,audit_consumer,project_external_lock,exact_projected_lock_bytes)
from pack_roles import read,scan,verify_installed
from package_build import (BASE,TREE,BUN_SHA,load_admission,source_state,git,write,run,inventory,
                           data_lock,verify_lock_rows,exact_registry_installs,vendor_pins,scan_js_imports,
                           build_artifact,file_digest,prepare_compiler,verify_compiler_after,
                           compiler_environment,admitted_artifact_manifest)
from browser_host import token_check,run_browser
from tooltip_browser import run_tooltip_browser
from menu_browser import browser_run as run_menu_browser

BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION="156.0.8078.159"
CONSUMER_FILES=("host.tsx","host.html","tokens.mjs","types-positive.tsx","types-negative.tsx",
                "token-types.ts","runtime-refusals.mjs","engine-leak.mjs","test-kit-leak.mjs","stray-css.mjs",
                "runtime-public.mjs","tooltip-host.tsx","tooltip-host.html","menu-host.tsx","menu-host.html")

CONSUMER_PROCEDURES = (
    'README.md',
    'browser_host.py',
    'engine-leak.mjs',
    'expectations-v1.json',
    'host.html',
    'host.tsx',
    'joined-expectation-v2.json',
    'menu-host.html',
    'menu-host.tsx',
    'menu-serial-expectation-v1.json',
    'menu_browser.py',
    'run_consumer.py',
    'runtime-public.mjs',
    'runtime-refusals.mjs',
    'stray-css.mjs',
    'test-kit-leak.mjs',
    'test_joined_package.py',
    'test_lock_projection.py',
    'test_menu_policy.py',
    'test_pack_roles.py',
    'test_package_stage.py',
    'test_tooltip_policy.py',
    'test_workspace_guard.py',
    'token-types.ts',
    'tokens.mjs',
    'tooltip-host.html',
    'tooltip-host.tsx',
    'tooltip-serial-expectation-v1.json',
    'tooltip_browser.py',
    'types-negative.tsx',
    'types-positive.tsx',
)
CONSUMER_CHANGED = (
    'tests/consumers/ui-only/menu-host.html',
    'tests/consumers/ui-only/menu-host.tsx',
    'tests/consumers/ui-only/menu-serial-expectation-v1.json',
    'tests/consumers/ui-only/menu_browser.py',
    'tests/consumers/ui-only/run_consumer.py',
    'tests/consumers/ui-only/runtime-public.mjs',
    'tests/consumers/ui-only/runtime-refusals.mjs',
    'tests/consumers/ui-only/test_menu_policy.py',
    'tests/consumers/ui-only/test_package_stage.py',
    'tests/consumers/ui-only/test_tooltip_policy.py',
    'tests/consumers/ui-only/types-negative.tsx',
    'tests/consumers/ui-only/types-positive.tsx',
)

def joined_source_state(admission):
    result=source_state(admission)
    require({p.name for p in HERE.iterdir() if p.is_file()}==set(CONSUMER_PROCEDURES),"consumer-procedure-inventory")
    names=["tests/consumers/ui-only/"+n for n in CONSUMER_PROCEDURES]
    require(tuple(sorted(git("diff","--name-only",BASE,"HEAD","--",*names).decode().splitlines()))==CONSUMER_CHANGED,
            "current-consumer-procedure-scope")
    for name in names:
        raw=read(ROOT/name)
        require(git("show","HEAD:"+name)==raw,"consumer-procedure-source")
        result["pins"][name]=pin(raw)
    return result

def prepare_consumer(directory,tarball):
    directory.mkdir()
    write(directory/"package.json",{"name":"solace-ui015-private-host","version":"0.0.0",
        "private":True,"type":"module","dependencies":{
            PACKAGE:"file:../pack-one/"+tarball.name,"react":DEV["react"],"react-dom":DEV["react-dom"]},
        "devDependencies":{"@types/react":DEV["@types/react"],"@types/react-dom":DEV["@types/react-dom"]}})
    for name in CONSUMER_FILES:(directory/name).write_bytes(read(HERE/name))
    common={"target":"ESNext","module":"Preserve","moduleResolution":"bundler",
            "lib":["ESNext"],"types":[],"strict":True,"noEmit":True,
            "noUncheckedIndexedAccess":True,"skipLibCheck":False}
    web=common|{"lib":["ESNext","DOM","DOM.Iterable"],"jsx":"react-jsx"}
    write(directory/"tsconfig.json",{"compilerOptions":web,"files":["host.tsx","types-positive.tsx","tooltip-host.tsx","menu-host.tsx"]})
    write(directory/"tsconfig.tokens.json",{"compilerOptions":common,"files":["token-types.ts"]})
    write(directory/"tsconfig.negative.json",{"compilerOptions":web,"files":["types-negative.tsx"]})


def build_consumer(bun,consumer,out,env,logs,steps,label,entry,external=False):
    dest=out/("bundle-"+label);dest.mkdir()
    command=[bun,"build",entry,"--target=browser","--format=esm","--minify",
             "--outdir="+str(dest),"--metafile="+str(dest/"metafile.json")]
    if external:command.append("--packages=external")
    run(command,consumer,env,logs,steps,"actual-compile-"+label)
    meta=json.loads(read(dest/"metafile.json"))
    files={p.name:read(p) for p in dest.iterdir() if p.is_file() and p.name!="metafile.json"}
    require(files and all(Path(p).suffix in {".js",".css"} for p in files),"consumer-output-role")
    js=[p for p in files if p.endswith(".js")]
    require(len(js)==1,"actual-consumer-js-role")
    scanned=scan_js_imports(bun,dest/js[0],consumer,env,logs,steps,"scan-consumer-"+label)
    return meta,files,{"metafile":pin(read(dest/"metafile.json")),"outputs":{p:pin(v) for p,v in files.items()},
                      "actualEmittedImports":scanned}


def graph_refusal(meta,role):
    try:
        audit_consumer(meta,role)
    except Refusal as e:
        return {"status":"Fail","actualReason":str(e)}
    raise Refusal("leakage-negative-unexpected-pass")


def actual_consumers(bun,browser,py_version,out,env,logs,steps,receipt,stage,accepted,expected,tooltip_expected,menu_expected,menu_supplements,admission):
    seed=out/"seed-consumer";clean=out/"clean-consumer"
    for target in (seed,clean):prepare_consumer(target,stage["tar"])
    install=[bun,"install","--offline","--ignore-scripts","--linker=hoisted"]
    projected=project_external_lock(accepted,json.loads(read(seed/"package.json")),read(stage["tar"]))
    consumer_lock=exact_projected_lock_bytes(projected,read(ROOT/"bun.lock"))
    for directory in (seed,clean):(directory/"bun.lock").write_bytes(consumer_lock)
    run([*install,"--frozen-lockfile"],seed,env,logs,steps,"seed-projected-frozen-consumer-install")
    require(read(seed/"bun.lock")==consumer_lock,"consumer-seed-lock-drift")
    run([*install,"--frozen-lockfile"],clean,env,logs,steps,"clean-frozen-consumer-install")
    require(read(clean/"bun.lock")==consumer_lock,"consumer-lock-drift")
    lock_rows=data_lock(bun,clean,env,logs,steps,"consumer-lock-readback")
    registry=verify_lock_rows(lock_rows,accepted,PACKAGE)
    tar=read(stage["tar"])
    installed=clean/"node_modules"/PACKAGE
    registry_trees=exact_registry_installs((seed,clean),env)
    receipt["install"]={"seed":verify_installed(seed/"node_modules"/PACKAGE,stage["files"],tar),
        "frozen":verify_installed(installed,stage["files"],tar),"lock":pin(consumer_lock),
        "registryIntegrity":registry,"exactRegistryTrees":registry_trees,"vendor":vendor_pins(clean,admission),"sourceFallback":False,
        "lockOrigin":"Exact accepted registry row projection plus actual local tar SHA512 SRI; both fresh frozen installs actually verified."}
    run([bun,"check","--no-script","-p","tsconfig.json"],clean,env,logs,steps,"typed-public-web")
    run([bun,"check","--no-script","-p","tsconfig.tokens.json"],clean,env,logs,steps,"typed-token-no-dom")
    refused_stdout,refused_stderr=run([bun,"check","--no-script","-p","tsconfig.negative.json"],
        clean,env,logs,steps,"typed-private-raw-refusals",None)
    diagnostic=re.findall(rb"types-negative\.tsx\((\d+),\d+\): error TS(\d+):",refused_stdout+refused_stderr)
    lines={int(n) for n,_ in diagnostic}
    require({1,2,3,4,6,8,9,10,13,14,15,18,19,20,21}<=lines,"typed-negative-coverage")
    receipts_raw,_=run([bun,"runtime-refusals.mjs"],clean,env,logs,steps,"actual-runtime-private-refusals")
    runtime_refusals=json.loads(receipts_raw)
    require(len(runtime_refusals)==11 and all(x["refused"] is True for x in runtime_refusals)
            and (installed/"dist/buttons/buttons.js").is_file(),"runtime-export-refusals")
    # All paths below are from the clean installed package, not checkout aliases.
    observed,_=run([bun,"tokens.mjs"],clean,env,logs,steps,"actual-native-token-import")
    token=json.loads(observed);token_check(token,expected)
    raw_public,_=run([bun,"runtime-public.mjs"],clean,env,logs,steps,"actual-direct-public-entry-loads")
    public=json.loads(raw_public)
    want_exports={
        "tokens":["SEMANTIC_THEMES","SEMANTIC_TOKEN_ROLES","validateSemanticTokens"],
        "theme":["ThemeProvider"],"buttons":["Button","IconButton"],
        "selection-controls":["Checkbox","ToggleButton"],
        "status":["NotificationRegion","StatusMessage","createNotificationQueue","dismissNotification","upsertNotification"],
        "dialog":["Dialog"],"popover":["Popover"],"toolbar":["Toolbar"],"tooltip":["Tooltip"],"menu":["Menu"],
    }
    artifact_manifest=json.loads(stage["files"]["package.json"])
    require(set(public)=={"js","css"} and set(public["js"])==set(want_exports)
            and set(public["css"])==set(CSS),"direct-public-inventory")
    for name,names in want_exports.items():
        expected_path=artifact_manifest["exports"]["./"+name]["import"][2:]
        require(public["js"][name]=={"entry":"node_modules/solace-ui/"+expected_path,"exports":sorted(names)},
                "direct-public-js:"+name)
    for name in CSS:
        path=artifact_manifest["exports"]["./"+name]["import"][2:]
        require(public["css"][name]=={"entry":"node_modules/solace-ui/"+path,"pin":pin(stage["files"][path])},
                "direct-public-css:"+name)
    receipt.update({"typedRefusalDiagnostics":[[int(n),int(code)] for n,code in diagnostic],
                    "runtimeRefusals":runtime_refusals,"actualNativeToken":token,
                    "directPublicLoads":public})
    graphs={}
    bundles={}
    # The exact installed core physical tree was already verified against
    # the approved immutable cache. Only regular inventoried files can
    # justify a noncontributing same-package source edge.
    verified_core={"node_modules/@ui-sdk/core/"+name for name in
                   inventory((clean/"node_modules/@ui-sdk/core").resolve())}
    for role,entry in (("tokens","tokens.mjs"),("host","host.tsx"),("tooltip-host","tooltip-host.tsx"),("menu-host","menu-host.tsx")):
        meta,files,info=build_consumer(bun,clean,out,env,logs,steps,role,entry)
        info["audit"]=audit_consumer(meta,role,verified_core if role in {"host","tooltip-host","menu-host"} else ())
        require(not info["actualEmittedImports"],"unresolved-positive-consumer-import")
        graphs[role]=info;bundles[role]=files
    for control,entry,external,role in (("engine","engine-leak.mjs",True,"host"),
            ("test-kit","test-kit-leak.mjs",True,"host"),("stray-css","stray-css.mjs",False,"tokens")):
        meta,_,info=build_consumer(bun,clean,out,env,logs,steps,control,entry,external)
        audit=graph_refusal(meta,role)
        require(audit["actualReason"].startswith("forbidden-engine-workspace-testkit")
                if control!="stray-css" else audit["actualReason"]=="unexpected-token-consumer-input",
                "wrong-negative-graph-cause:"+control)
        if control in {"engine","test-kit"}:
            want="solace-sdk" if control=="engine" else "solace-test-kit/fixture-registry"
            require(any(row["path"]==want for row in info["actualEmittedImports"]),
                    "negative-external-edge-not-in-actual-output")
        graphs[control]={**info,"audit":audit,"executed":False}
    receipt["actualGraphs"]=graphs
    from playwright.sync_api import sync_playwright
    with sync_playwright() as pw:
        actual=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,
                                  timeout=60000,args=["--enable-automation"])
        try:
            argv=actual.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
            require(actual.version==BROWSER_VERSION and not any("--no-sandbox" in s or
                    "--disable-setuid-sandbox" in s for s in argv),"actual-browser-sandbox")
            receipt.update(browserExecuted=True,browserVersion=actual.version,sandboxActualArgsVerified=True)
            asset_paths={
                "/token.html":(b'<!doctype html><html lang="en"><meta charset="utf-8"><title>Token-only local consumer</title><script type="module" src="/token.js"></script></html>',"text/html"),
                "/token.js":(next(v for p,v in bundles["tokens"].items() if p.endswith(".js")),"text/javascript"),
                "/host.html":(read(clean/"host.html"),"text/html"),
                "/host.js":(next(v for p,v in bundles["host"].items() if p.endswith(".js")),"text/javascript"),
                "/theme.css":(read(installed/"dist/css/theme.css"),"text/css"),
                "/buttons.css":(read(installed/"dist/css/buttons.css"),"text/css"),
            }
            receipt["actualAssets"]={p:pin(raw) for p,(raw,_) in asset_paths.items()}
            receipt["actualBrowser"]=run_browser(actual,asset_paths,expected,out)
            tooltip_assets={
                "/fixture.html":(read(clean/"tooltip-host.html"),"text/html"),
                "/tooltip-host.js":(next(v for p,v in bundles["tooltip-host"].items() if p.endswith(".js")),"text/javascript"),
                "/theme.css":(read(installed/"dist/css/theme.css"),"text/css"),
                "/tooltip.css":(read(installed/"dist/css/tooltip.css"),"text/css"),
            }
            receipt["tooltipActualAssets"]={name:pin(raw) for name,(raw,_) in tooltip_assets.items()}
            receipt["tooltipActualBrowser"]={"scope":"Actual installed named Tooltip and ThemeProvider, exact opt-in local CSS roles only"}
            run_tooltip_browser(actual,tooltip_assets,tooltip_expected,out/"tooltip-browser",receipt["tooltipActualBrowser"])
            # Exact requested script route matches the installed host HTML. This
            # corrects the prior lost-workspace procedure's actual unserved-script failure.
            menu_assets={
                "/fixture.html":(read(clean/"menu-host.html"),"text/html"),
                "/menu-host.js":(next(v for p,v in bundles["menu-host"].items() if p.endswith(".js")),"text/javascript"),
                "/theme.css":(read(installed/"dist/css/theme.css"),"text/css"),
                "/menu.css":(read(installed/"dist/css/menu.css"),"text/css"),
            }
            receipt["menuActualAssets"]={name:pin(raw) for name,(raw,_) in menu_assets.items()}
            receipt["menuActualBrowser"]={"scope":"Actual installed named Menu and ThemeProvider, exact opt-in local CSS roles only"}
            menu_out=out/"menu-browser";menu_out.mkdir()
            run_menu_browser(actual,menu_assets,menu_expected,menu_supplements,menu_out,receipt["menuActualBrowser"])
        finally:actual.close()
    require(read(clean/"bun.lock")==consumer_lock
            and verify_installed(installed,stage["files"],tar)==receipt["install"]["frozen"]
            and exact_registry_installs((seed,clean),env)==registry_trees,
            "installed-artifact-or-lock-changed")


def main():
    main_parser=argparse.ArgumentParser(description=__doc__)
    main_parser.add_argument("--bun-executable",type=Path,required=True)
    main_parser.add_argument("--browser-executable",type=Path,required=True)
    main_parser.add_argument("--cache-dir",type=Path,required=True)
    main_parser.add_argument("--receipt-dir",type=Path,required=True)
    args=main_parser.parse_args()
    out=args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-receipt-directory")
    out.mkdir();logs=out/"logs";logs.mkdir()
    receipt={"schema":"solace.ui009.joined-consumer-qualification.v4","actualStatus":"Not run",
        "scope":"Private exact nineteen-subpath local packed artifact, selected actual installed Button/theme, Tooltip/theme and Menu/theme hosts, data-only token consumer. No public registry, product/editor, device or physical AT claim.",
        "browserExecuted":False,"steps":[]}
    status=4
    try:
        require(__debug__,"optimized-python-refused")
        bun=args.bun_executable.resolve(strict=True)
        browser=args.browser_executable.resolve(strict=True)
        cache=args.cache_dir.resolve(strict=True)
        require(file_digest(browser)["sha256"]==BROWSER_SHA,"wrong-browser-executable")
        require(importlib.metadata.version("playwright")=="1.62.0","wrong-playwright")
        admission=load_admission()
        original_bank=read(HERE/"expectations-v1.json")
        joined_bank=read(HERE/"joined-expectation-v2.json")
        serial_bank=read(HERE/"tooltip-serial-expectation-v1.json")
        tooltip_bank=read(ROOT/"packages/ui/tests/tooltip-focus/independent-expectation-v1.json")
        require(pin(original_bank)==admission["historicalBank"] and pin(joined_bank)==admission["joinedBank"]
                and pin(serial_bank)==admission["tooltipSerialBank"] and pin(tooltip_bank)==admission["tooltipBrowserBank"],
                "independent-bank-identity")
        menu_serial_bank=read(HERE/"menu-serial-expectation-v1.json")
        menu_dir=ROOT/"packages/ui/tests/menu-navigation"
        menu_bank=read(menu_dir/"independent-expectation-v1.json")
        supplement_names=("independent-default-prevented-key-supplement-v1.json",
                          "independent-ongoing-native-key-broker-negative-v1.json",
                          "independent-pointer-owner-opening-supplement-v1.json")
        menu_supplement_raw={n:read(menu_dir/n) for n in supplement_names}
        require(pin(menu_serial_bank)==admission["menuSerialBank"]
                and pin(menu_bank)==admission["menuBrowserBank"]
                and {n:pin(raw) for n,raw in menu_supplement_raw.items()}==admission["menuSupplements"],
                "independent-menu-bank-identity")
        menu_expected=json.loads(menu_bank);menu_serial=json.loads(menu_serial_bank)
        menu_supplements=[json.loads(menu_supplement_raw[n]) for n in supplement_names]
        require(menu_supplements[0]["originalBank"]==pin(menu_bank) and menu_supplements[1]["originalBank"]==pin(menu_bank)
                and menu_supplements[1]["priorPreventedSupplement"]==pin(menu_supplement_raw[supplement_names[0]])
                and menu_supplements[2]["basis"]["originalBank"]==pin(menu_bank)
                and menu_supplements[2]["basis"]["preventedBank"]==pin(menu_supplement_raw[supplement_names[0]])
                and menu_supplements[2]["basis"]["dispatchBank"]==pin(menu_supplement_raw[supplement_names[1]]),"independent-menu-supplement-binding")
        expected=json.loads(original_bank)
        joined=json.loads(joined_bank);serial=json.loads(serial_bank);tooltip_expected=json.loads(tooltip_bank)
        before=joined_source_state(admission)
        steps=receipt["steps"]
        env,initial_cache=compiler_environment(bun,cache,out,logs,steps,admission)
        receipt.update(source=before,acceptedSource={"revision":BASE,"tree":TREE},
            independentBanks={"original":pin(original_bank),"historicalJoined":pin(joined_bank),"tooltipSerial":pin(serial_bank),"tooltipBrowser":pin(tooltip_bank),
                              "menuSerial":pin(menu_serial_bank),"menuBrowser":pin(menu_bank),"menuSupplements":{n:pin(raw) for n,raw in menu_supplement_raw.items()}},
            bunVersion="1.5.0",bunRevision="1.5.0+9749a871a",
            bunExecutableSha256=BUN_SHA,browserExecutableSha256=BROWSER_SHA,playwrightVersion="1.62.0",
            cache={"inputEntries":len(initial_cache),"inputInventory":pin(manifest_bytes(initial_cache))})
        accepted=data_lock(bun,ROOT,env,logs,steps,"root-lock-readback")
        status=1
        manifest=admitted_artifact_manifest(admission)
        wanted=menu_serial["artifactManifestForecast"]["manifest"]
        previous=serial["registrationForecast"]["expectedManifest"]
        historical=joined["expectedArtifact"]
        require(len(previous["files"])+1==45 and
                {k:previous["exports"][k] for k in historical["exports"]}==historical["exports"]
                and set(previous["files"])-set(historical["files"])=={
                    "dist/tooltip/Tooltip.js","dist/tooltip/Tooltip.d.ts","dist/css/tooltip.css","dist/css/tooltip.css.d.ts"},
                "independent-historical-tooltip-artifact")
        require(manifest==wanted and len(manifest["files"])+1==50
                and {k:manifest["exports"][k] for k in previous["exports"]}==previous["exports"]
                and set(manifest["files"])-set(previous["files"])==set(menu_serial["artifactManifestForecast"]["newFileRoles"]),
                "independent-current-menu-artifact")
        compiler_roots,compiler_evidence=prepare_compiler(bun,out,env,logs,steps,admission,accepted)
        receipt["compiler"]=compiler_evidence
        one=build_artifact(bun,compiler_roots,out,env,logs,steps,"one",admission,manifest)
        two=build_artifact(bun,compiler_roots,out,env,logs,steps,"two",admission,manifest)
        require(one["files"]==two["files"] and read(one["tar"])==read(two["tar"]),
                "deterministic-staged-build-or-tar-drift")
        receipt["staged"]={"sourceManifest":pin(read(ROOT/"packages/ui/package.json")),
            "artifactManifest":manifest,"exactFilesRepeat":True,"exactTarRepeat":True,
            "producers":[one["producer"],two["producer"]],"archives":[one["archive"],two["archive"]]}
        verify_compiler_after(compiler_roots,compiler_evidence,env)
        actual_consumers(bun,browser,"1.62.0",out,env,logs,steps,receipt,one,accepted,expected,tooltip_expected,menu_expected,menu_supplements,admission)
        verify_compiler_after(compiler_roots,compiler_evidence,env)
        require(joined_source_state(admission)==before and inventory(cache)==initial_cache,
                "source-or-shared-cache-changed")
        receipt.update(actualStatus="Pass",acceptedSourceAndSharedCacheUnchanged=True)
        status=0
    except Exception as e:
        receipt.update(actualStatus="Not run" if status==4 else "Fail",
                       failureType=type(e).__name__,failure=str(e)[:300])
    write(out/"consumer-receipt.json",receipt)
    print(receipt["actualStatus"],receipt.get("failure","actual-staged-menu-ui-only-consumer"))
    return status

if __name__=="__main__":
    raise SystemExit(main())
