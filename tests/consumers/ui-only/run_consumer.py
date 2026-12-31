#!/usr/bin/env python3
"""Private staged UI-015 local package + actual frozen consumer proof.

No workspace package registration, root lock edit, registry publishing,
editor scope, or physical AT/device qualification. Every generated package,
consumer lock, artifact, and observation lives in a fresh external directory.
"""
import argparse
import importlib.metadata
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "packages/ui/scripts"))
from package_stage import (ENTRIES,CSS,VENDOR,PEER,DEV,PACKAGE,VERSION,Refusal,require,pin,
                           admit_source_manifest,artifact_manifest,manifest_bytes,audit_producer,audit_consumer,
                           project_external_lock,exact_projected_lock_bytes)
from pack_roles import read,scan,verify_archive,verify_installed
from browser_host import token_check,run_browser

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
BASE="789dcd055db7268556c0ece4afa24a949567463e"
TREE="fe7eabee89e26cd7a9690119fd8e0a247e002741"
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION="156.0.8078.159"
CONSUMER_FILES=("host.tsx","host.html","tokens.mjs","types-positive.tsx","types-negative.tsx",
                "token-types.ts","runtime-refusals.mjs","engine-leak.mjs","test-kit-leak.mjs","stray-css.mjs")
REGISTRY={"@types/react","@types/react-dom","@ui-sdk/core","@ui-sdk/react","csstype","react","react-dom","scheduler"}


def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT,timeout=20)

def write(path, value):
    path.write_bytes(manifest_bytes(value))

def source_state(expected):
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    require(git("rev-parse",BASE+"^{tree}").decode().strip()==TREE
            and subprocess.run(["git","merge-base","--is-ancestor",BASE,"HEAD"],cwd=ROOT).returncode==0,
            "accepted-base")
    require(not git("diff","--name-only",BASE,"HEAD","--","packages/ui","bun.lock","package.json"),
            "shared-source-manifest-or-lock-change")
    pins={}
    for name,wanted in expected["basis"]["sourcePins"].items():
        raw=read(ROOT/name)
        require(pin(raw)==wanted and git("show",BASE+":"+name)==raw,"original-source-identity")
        pins[name]=wanted
    for p in sorted(HERE.glob("*")):
        if p.is_file():
            pins[p.relative_to(ROOT).as_posix()]=pin(read(p))
    return {"revision":git("rev-parse","HEAD").decode().strip(),
            "tree":git("rev-parse","HEAD^{tree}").decode().strip(),"pins":pins}


def run(command,cwd,env,logs,steps,label,expected=0,timeout=120):
    try:
        p=subprocess.run([str(x) for x in command],cwd=cwd,env=env,capture_output=True,timeout=timeout)
        status=p.returncode;stdout=p.stdout;stderr=p.stderr
    except subprocess.TimeoutExpired as e:
        status=None;stdout=e.stdout or b"";stderr=e.stderr or b""
    (logs/(label+".stdout")).write_bytes(stdout)
    (logs/(label+".stderr")).write_bytes(stderr)
    steps.append({"name":label,"actualExit":status,"stdout":pin(stdout),"stderr":pin(stderr)})
    require(status is not None and (status!=0 if expected is None else status==expected),
            label+"-exit:"+str(status))
    return stdout,stderr


def inventory(root):
    """Exact leaf content/link identity for accepted local cache copies."""
    require(root.is_dir() and not root.is_symlink(),"cache-root")
    rows={}
    count=0
    for p in sorted(root.rglob("*")):
        name=p.relative_to(root).as_posix()
        if p.is_symlink():
            require(p.resolve(strict=True).is_relative_to(root.resolve()),"cache-alias-escape")
            rows[name]={"link":os.readlink(p)}
        elif p.is_file():
            rows[name]=pin(read(p,MAX_CACHE_FILE));count+=1
        else:
            require(p.is_dir(),"cache-nonregular")
        require(len(rows)<=10000,"cache-extent")
    return rows
MAX_CACHE_FILE=16*1024*1024


def data_lock(bun,root,env,logs,steps,label):
    script='console.log(JSON.stringify(Bun.JSONC.parse(await Bun.file("bun.lock").text())))'
    raw,_=run([bun,"-e",script],root,env,logs,steps,label)
    value=json.loads(raw)
    require(isinstance(value.get("packages"),dict),"lock-structure")
    return value


def verify_lock_rows(current,accepted,package_name=None):
    rows=current["packages"]
    names=set(rows)
    expected=REGISTRY|({package_name} if package_name else set())
    require(names==expected,"external-lock-package-inventory")
    for name in REGISTRY:
        require(rows[name]==accepted["packages"][name],"external-lock-registry-drift:"+name)
    return {name:rows[name][-1] for name in sorted(REGISTRY)}


def exact_registry_installs(owners,env):
    # Inspect physical installed package roles, not just projected lock
    # records or the presence of manifest/version fields.
    cache=Path(env["BUN_INSTALL_CACHE_DIR"]).resolve()
    observed={}
    for name in sorted(REGISTRY):
        aliases=[p for p in (cache/name).iterdir() if p.is_symlink()]
        require(len(aliases)==1,"approved-cache-package-alias:"+name)
        original=aliases[0].resolve(strict=True)
        require(original.is_relative_to(cache),"cache-alias-escape")
        reference=inventory(original)
        require(reference and all("sha256" in row for row in reference.values()),"nonregular-registry-tree")
        for owner in owners:
            physical=(owner/"node_modules"/name).resolve(strict=True)
            require(physical.is_relative_to(owner.resolve()) and inventory(physical)==reference,
                    "installed-registry-tree-drift:"+name)
        observed[name]={"regularFiles":len(reference),"inventory":pin(manifest_bytes(reference))}
    return observed


def vendor_pins(owner,expected):
    rows={}
    for name,wanted in expected["basis"]["vendorPins"].items():
        p=owner/"node_modules/@ui-sdk"/name
        resolved=p.resolve(strict=True)
        require(resolved.is_relative_to(owner.resolve()),"vendor-install-escape")
        raw=read(resolved)
        require(pin(raw)==wanted,"installed-vendor-source-drift:"+name)
        rows[name]=wanted
    return rows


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
    write(directory/"tsconfig.json",{"compilerOptions":web,"files":["host.tsx","types-positive.tsx"]})
    write(directory/"tsconfig.tokens.json",{"compilerOptions":common,"files":["token-types.ts"]})
    write(directory/"tsconfig.negative.json",{"compilerOptions":web,"files":["types-negative.tsx"]})


def scan_js_imports(bun,path,cwd,env,logs,steps,label):
    script='console.log(JSON.stringify(new Bun.Transpiler({loader:"js"}).scanImports(await Bun.file(process.argv[1]).text())))'
    raw,_=run([bun,"-e",script,str(path)],cwd,env,logs,steps,label)
    rows=json.loads(raw)
    require(isinstance(rows,list) and all(isinstance(r,dict) and isinstance(r.get("path"),str) for r in rows),
            "actual-emitted-import-scan")
    return rows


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


def build_artifact(bun,compiler_roots,out,env,logs,steps,label,expected,manifest):
    artifact=out/("artifact-"+label);artifact.mkdir()
    build=out/("producer-"+label);build.mkdir()
    evidence={}
    for name,(entry,declarations,_,_) in ENTRIES.items():
        work=build/name;work.mkdir()
        compiler=compiler_roots["token" if name=="tokens" else "web"]
        command=[bun,"build","packages/ui/src/"+entry,"--dts","--format=esm","--target=browser",
                 "--packages=external","--outdir="+str(work),
                 "--metafile="+str(work/"metafile.json")]
        run(command,compiler,env,logs,steps,"producer-"+label+"-"+name)
        graph=read(work/"metafile.json")
        stem=Path(entry).stem
        scanned=scan_js_imports(bun,work/(stem+".js"),compiler,env,logs,steps,"scan-"+label+"-"+name)
        observed=audit_producer(json.loads(graph),name,scanned)
        admitted={stem+".js",*declarations}
        omitted={stem+".aot.ts","metafile.json"}
        require({p.name for p in work.iterdir()}==admitted|omitted,"producer-emitted-role-inventory:"+name)
        target=artifact/"dist"/name;target.mkdir(parents=True)
        for filename in sorted(admitted):
            raw=read(work/filename);require(raw,"empty-artifact-role")
            (target/filename).write_bytes(raw)
        evidence[name]={"graph":pin(graph),"audit":observed,
                        "staged":{f:pin(read(target/f)) for f in sorted(admitted)},
                        "excludedAot":pin(read(work/(stem+".aot.ts")))}
    css=artifact/"dist/css";css.mkdir()
    for name in CSS:
        raw=read(ROOT/"packages/ui/src"/name)
        require(pin(raw)==expected["basis"]["sourcePins"]["packages/ui/src/"+name],"css-source-drift")
        (css/name).write_bytes(raw)
        # Explicit type-only side-effect entry. No ambient CSS wildcard or
        # claimed JS values. Runtime import/default points at exact CSS.
        (css/(name+".d.ts")).write_bytes(b"export {};\n")
    write(artifact/"package.json",manifest)
    files=scan(artifact)
    require(set(files)=={"package.json",*manifest["files"]},"staged-files-manifest")
    pack=out/("pack-"+label);pack.mkdir()
    run([bun,"pm","pack","--ignore-scripts","--destination",str(pack)],
        artifact,env,logs,steps,"pack-"+label)
    tar=pack/(PACKAGE+"-"+VERSION+".tgz")
    require(tuple(pack.iterdir())==(tar,),"pack-output")
    archive=verify_archive(tar,files)
    return {"artifact":artifact,"files":files,"tar":tar,"archive":archive,"producer":evidence}


def file_digest(path):
    import hashlib
    h=hashlib.sha256();size=0
    with path.open("rb") as stream:
        while raw:=stream.read(1024*1024):
            h.update(raw);size+=len(raw)
    return {"bytes":size,"sha256":h.hexdigest()}


def actual_consumers(bun,browser,py_version,out,env,logs,steps,receipt,stage,accepted,expected):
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
        "registryIntegrity":registry,"exactRegistryTrees":registry_trees,"vendor":vendor_pins(clean,expected),"sourceFallback":False,
        "lockOrigin":"Exact accepted registry row projection plus actual local tar SHA512 SRI; both fresh frozen installs actually verified."}
    run([bun,"check","--no-script","-p","tsconfig.json"],clean,env,logs,steps,"typed-public-web")
    run([bun,"check","--no-script","-p","tsconfig.tokens.json"],clean,env,logs,steps,"typed-token-no-dom")
    refused_stdout,refused_stderr=run([bun,"check","--no-script","-p","tsconfig.negative.json"],
        clean,env,logs,steps,"typed-private-raw-refusals",None)
    diagnostic=re.findall(rb"types-negative\.tsx\((\d+),\d+\): error TS(\d+):",refused_stdout+refused_stderr)
    lines={int(n) for n,_ in diagnostic}
    require({1,2,3,4,6,8}<=lines,"typed-negative-coverage")
    receipts_raw,_=run([bun,"runtime-refusals.mjs"],clean,env,logs,steps,"actual-runtime-private-refusals")
    runtime_refusals=json.loads(receipts_raw)
    require(len(runtime_refusals)==4 and all(x["refused"] is True for x in runtime_refusals)
            and (installed/"dist/buttons/buttons.js").is_file(),"runtime-export-refusals")
    # All paths below are from the clean installed package, not checkout aliases.
    observed,_=run([bun,"tokens.mjs"],clean,env,logs,steps,"actual-native-token-import")
    token=json.loads(observed);token_check(token,expected)
    receipt.update({"typedRefusalDiagnostics":[[int(n),int(code)] for n,code in diagnostic],
                    "runtimeRefusals":runtime_refusals,"actualNativeToken":token})
    graphs={}
    bundles={}
    # The exact installed core physical tree was already verified against
    # the approved immutable cache. Only regular inventoried files can
    # justify a noncontributing same-package source edge.
    verified_core={"node_modules/@ui-sdk/core/"+name for name in
                   inventory((clean/"node_modules/@ui-sdk/core").resolve())}
    for role,entry in (("tokens","tokens.mjs"),("host","host.tsx")):
        meta,files,info=build_consumer(bun,clean,out,env,logs,steps,role,entry)
        info["audit"]=audit_consumer(meta,role,verified_core if role=="host" else ())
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
        finally:actual.close()
    require(read(clean/"bun.lock")==consumer_lock
            and verify_installed(installed,stage["files"],tar)==receipt["install"]["frozen"]
            and exact_registry_installs((seed,clean),env)==registry_trees,
            "installed-artifact-or-lock-changed")


def prepare_compiler(bun,out,env,logs,steps,expected,accepted):
    # Bun 1.5's declaration checker selects the nearest *physical* config
    # even when a CLI raw bundler override is supplied. Copy admitted source
    # bytes without edits into two external compilation directories. The
    # consumer never resolves anything from these directories.
    compiler_meta={"name":"solace-ui015-private-compiler","version":"0.0.0",
        "private":True,"type":"module","dependencies":VENDOR|{"react":DEV["react"],"react-dom":DEV["react-dom"]},
        "devDependencies":{"@types/react":DEV["@types/react"],"@types/react-dom":DEV["@types/react-dom"]}}
    seed=out/"compiler-seed";owner=out/"compiler";seed.mkdir();owner.mkdir()
    for directory in (seed,owner):write(directory/"package.json",compiler_meta)
    install=[bun,"install","--offline","--ignore-scripts","--linker=hoisted"]
    projected=project_external_lock(accepted,compiler_meta)
    lock=exact_projected_lock_bytes(projected,read(ROOT/"bun.lock"))
    for directory in (seed,owner):(directory/"bun.lock").write_bytes(lock)
    run([*install,"--frozen-lockfile"],seed,env,logs,steps,"compiler-seed-projected-frozen-install")
    require(read(seed/"bun.lock")==lock,"compiler-seed-lock-drift")
    run([*install,"--frozen-lockfile"],owner,env,logs,steps,"compiler-clean-frozen-install")
    require(read(owner/"bun.lock")==lock,"compiler-lock-drift")
    registry=verify_lock_rows(data_lock(bun,owner,env,logs,steps,"compiler-lock-readback"),accepted)
    base=json.loads(read(ROOT/"packages/ui/tsconfig.json"))
    web=json.loads(read(ROOT/"packages/ui/tsconfig.web.json"))
    require(web["extends"]=="./tsconfig.json" and set(base)=={"compilerOptions","include"}
            and set(web)=={"compilerOptions","include","extends"},"unreviewed-config-inheritance")
    # Include only the admitted original source files. CSS remains data and
    # is never included in a token build or implicitly imported by web JS.
    token_names=set(ENTRIES["tokens"][2])
    web_names={name for entry in ENTRIES if entry!="tokens" for name in ENTRIES[entry][2]}|set(CSS)
    result={};compiler_roots={}
    for role,names,opts in (("token",token_names,base["compilerOptions"]),
                            ("web",web_names,base["compilerOptions"]|web["compilerOptions"])):
        mirror=owner/role;mirror.mkdir()
        code=mirror/"packages/ui/src";code.mkdir(parents=True)
        write(mirror/"tsconfig.json",{"compilerOptions":opts,
             "include":["packages/ui/src/"+name for name in sorted(names) if name.endswith((".ts",".tsx"))]})
        files={}
        for name in sorted(names):
            source="packages/ui/src/"+name
            raw=read(ROOT/source)
            require(raw==git("show",BASE+":"+source) and
                    pin(raw)==expected["basis"]["sourcePins"][source],"compiler-original-identity")
            dest=code/name
            dest.write_bytes(raw)
            require(read(dest)==raw,"compiler-mirror-copy")
            files[source]=pin(raw)
        compiler_roots[role]=mirror
        result[role]={"sourcePins":files,"physicalConfig":pin(read(mirror/"tsconfig.json")),
                      "resolvedCompilerOptions":opts}
    evidence={"manifest":pin(read(owner/"package.json")),"lock":pin(lock),
        "registryIntegrity":registry,"exactRegistryTrees":exact_registry_installs((seed,owner),env),
        "vendor":vendor_pins(owner,expected),"mirrors":result,
        "lockOrigin":"Exact eight accepted full raw registry rows + external fixture workspace row; no fresh resolver claim."}
    return compiler_roots,evidence


def verify_compiler_after(roots,evidence,env):
    owner=roots["token"].parent
    require(pin(read(owner/"package.json"))==evidence["manifest"]
            and pin(read(owner/"bun.lock"))==evidence["lock"]
            and exact_registry_installs((owner.parent/"compiler-seed",owner),env)==evidence["exactRegistryTrees"],
            "compiler-manifest-or-lock-changed")
    for role,root in roots.items():
        mirror=evidence["mirrors"][role]
        require(pin(read(root/"tsconfig.json"))==mirror["physicalConfig"],"compiler-config-changed")
        code=root/"packages/ui/src"
        require({p.relative_to(root).as_posix() for p in code.iterdir()}==set(mirror["sourcePins"]),
                "compiler-mirror-inventory")
        for source,wanted in mirror["sourcePins"].items():
            require(pin(read(root/source))==wanted and read(root/source)==read(ROOT/source),
                    "compiler-mirror-changed")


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
    receipt={"schema":"solace.ui015.staged-consumer-qualification.v1","actualStatus":"Not run",
        "scope":"Private external staged nine-subpath artifact only; current accepted component source preserved. No workspace registration, package distribution, product/editor, device or physical AT claim.",
        "browserExecuted":False,"steps":[]}
    status=4
    try:
        require(__debug__,"optimized-python-refused")
        bun=args.bun_executable.resolve(strict=True)
        browser=args.browser_executable.resolve(strict=True)
        cache=args.cache_dir.resolve(strict=True)
        require(file_digest(bun)["sha256"]==BUN_SHA,"wrong-bun-executable")
        require(file_digest(browser)["sha256"]==BROWSER_SHA,"wrong-browser-executable")
        require(importlib.metadata.version("playwright")=="1.62.0","wrong-playwright")
        home=out/"home";home.mkdir()
        copied=home/"cache"
        initial_cache=inventory(cache)
        require(len(initial_cache)==2822,"approved-cache-inventory")
        shutil.copytree(cache,copied,symlinks=True)
        require(inventory(copied)==initial_cache,"copied-cache-drift")
        env={"HOME":str(home),"PATH":str(bun.parent)+":/usr/bin:/bin",
             "BUN_INSTALL_CACHE_DIR":str(copied),"LANG":"C.UTF-8","LC_ALL":"C.UTF-8","TZ":"UTC",
             "NODE_ENV":"production"}
        steps=receipt["steps"]
        version,_=run([bun,"--version"],ROOT,env,logs,steps,"bun-version")
        revision,_=run([bun,"--revision"],ROOT,env,logs,steps,"bun-revision")
        require(version.decode().strip()=="1.5.0" and revision.decode().strip()=="1.5.0+9749a871a",
                "wrong-bun-version")
        expected=json.loads(read(HERE/"expectations-v1.json"))
        before=source_state(expected)
        receipt.update(source=before,acceptedSource={"revision":BASE,"tree":TREE},
            bunVersion=version.decode().strip(),bunRevision=revision.decode().strip(),
            bunExecutableSha256=BUN_SHA,browserExecutableSha256=BROWSER_SHA,playwrightVersion="1.62.0",
            cache={"inputEntries":len(initial_cache),"inputInventory":pin(manifest_bytes(initial_cache))})
        accepted=data_lock(bun,ROOT,env,logs,steps,"root-lock-readback")
        status=1
        source_manifest=json.loads(read(ROOT/"packages/ui/package.json"))
        manifest=artifact_manifest(admit_source_manifest(source_manifest))
        compiler_roots,compiler_evidence=prepare_compiler(bun,out,env,logs,steps,expected,accepted)
        receipt["compiler"]=compiler_evidence
        one=build_artifact(bun,compiler_roots,out,env,logs,steps,"one",expected,manifest)
        two=build_artifact(bun,compiler_roots,out,env,logs,steps,"two",expected,manifest)
        require(one["files"]==two["files"] and read(one["tar"])==read(two["tar"]),
                "deterministic-staged-build-or-tar-drift")
        receipt["staged"]={"sourceManifest":pin(read(ROOT/"packages/ui/package.json")),
            "artifactManifest":manifest,"exactFilesRepeat":True,"exactTarRepeat":True,
            "producers":[one["producer"],two["producer"]],"archives":[one["archive"],two["archive"]]}
        verify_compiler_after(compiler_roots,compiler_evidence,env)
        actual_consumers(bun,browser,"1.62.0",out,env,logs,steps,receipt,one,accepted,expected)
        verify_compiler_after(compiler_roots,compiler_evidence,env)
        require(source_state(expected)==before and inventory(cache)==initial_cache,
                "source-or-shared-cache-changed")
        receipt.update(actualStatus="Pass",acceptedSourceAndSharedCacheUnchanged=True)
        status=0
    except Exception as e:
        receipt.update(actualStatus="Not run" if status==4 else "Fail",
                       failureType=type(e).__name__,failure=str(e)[:300])
    write(out/"consumer-receipt.json",receipt)
    print(receipt["actualStatus"],receipt.get("failure","actual-staged-ui-only-consumer"))
    return status


if __name__=="__main__":
    raise SystemExit(main())
