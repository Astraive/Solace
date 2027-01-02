"""Owner-only finite UI package compiler. No browser/test harness imports.

The exact admitted local sources are mirrored into physical isolated Bun
compiler roots with the accepted external lock rows. Product runtime never
resolves these mirrors. All generated output is staged outside the checkout.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
from package_stage import (ENTRIES,CSS,VENDOR,PEER,DEV,PACKAGE,VERSION,Refusal,require,pin,
                           admit_source_manifest,artifact_manifest,manifest_bytes,audit_producer,
                           project_external_lock,exact_projected_lock_bytes)
from pack_roles import read,scan,verify_archive
from workspace_guard import read_manifest, verify_menu_manifest_extension, verify_tooltip_config_extension

ROOT = Path(__file__).resolve().parents[3]
OWNER = ROOT / "packages/ui"
BASE = "53f9e71844c07583fb8cddf4338d4c07bfdd5bf7"
TREE = "69942ec43ef29706e928257d2a795e96a8604f6b"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
REGISTRY = {"@types/react","@types/react-dom","@ui-sdk/core","@ui-sdk/react","csstype","react","react-dom","scheduler"}
MAX_CACHE_FILE = 16*1024*1024
ACCEPTED_OWNER_FILES = ("package_stage.py","pack_roles.py","workspace_guard.py","package_build.py","build-workspace.py","package-admission.json","package-admission-tooltip-v2.json")
CHANGED_OWNER_FILES = ("package_stage.py","workspace_guard.py","package_build.py","build-workspace.py","package-admission-menu-v3.json")
OWNER_FILES = tuple(dict.fromkeys(ACCEPTED_OWNER_FILES+CHANGED_OWNER_FILES))
CONFIG_APPEND = {
    "packages/ui/tsconfig.web.json": ("src/Menu.tsx",),
    "packages/ui/tsconfig.web-test.json": ("src/Menu.tsx","tests/menu-navigation.test.tsx","tests/menu-navigation/fixture.tsx"),
}
NEW_SOURCE_FILES = (
    'packages/ui/src/Menu.tsx',
    'packages/ui/src/MenuItem.tsx',
    'packages/ui/src/menu.css',
    'packages/ui/tests/menu-navigation.test.tsx',
    'packages/ui/tests/menu-navigation/README.md',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/1e5ae24-actual-browser-receipt.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/1e5ae24-forced-reduced-Fail.png',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/4473e67-actual-browser-receipt.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/4eeaca3-actual-browser-receipt.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/58cc2df-actual-browser-receipt.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/5f05fa4-actual-browser-receipt.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/5f05fa4-forced-reduced-Fail.png',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/8194d74-actual-browser-fail-projection.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/9edca27-actual-browser-receipt.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/actual-compiler-metafiles.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/actual-verification-logs.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/all-disabled-open.png',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/b3bc865-actual-browser-receipt.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/diagnostic-key-chronology-4473e67.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/diagnostic-key-identity-4473e67.json.gz',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/disabled-click.png',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/forced-reduced.png',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/keyboard-open.png',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/pointer-archive-highlight.png',
    'packages/ui/tests/menu-navigation/evidence/provisional-9edca27/qualification-v1.json',
    'packages/ui/tests/menu-navigation/fixture.html',
    'packages/ui/tests/menu-navigation/fixture.tsx',
    'packages/ui/tests/menu-navigation/independent-default-prevented-key-supplement-v1.json',
    'packages/ui/tests/menu-navigation/independent-expectation-v1.json',
    'packages/ui/tests/menu-navigation/independent-ongoing-native-key-broker-negative-v1.json',
    'packages/ui/tests/menu-navigation/independent-pointer-owner-opening-supplement-v1.json',
    'packages/ui/tests/menu-navigation/run-menu-browser.py',
    'packages/ui/tests/menu-navigation/tsconfig.json',
)
NEW_COMPILER_FILES = frozenset({"packages/ui/src/Menu.tsx","packages/ui/src/MenuItem.tsx","packages/ui/src/menu.css"})


def load_admission():
    value = json.loads(read(OWNER/"scripts/package-admission-menu-v3.json"))
    require(value["schema"] == "solace.ui009.owner-admission.v3"
            and value["revision"] == BASE and value["tree"] == TREE
            and set(value["newSourcePins"])==set(NEW_SOURCE_FILES)
            and set(value["sourceConfigAfter"])==set(CONFIG_APPEND)
            and set(value["acceptedOwnerPins"])=={"packages/ui/scripts/"+f for f in ACCEPTED_OWNER_FILES}
            and pin(read(OWNER/"scripts/package-admission.json"))==value["historicalOwnerAdmission"]
            and pin(read(OWNER/"scripts/package-admission-tooltip-v2.json"))==value["historicalTooltipAdmission"]
            and set(value["independentAcceptedPins"])==set(value["independentAcceptedPaths"]),
            "current-admission")
    return value


def source_state(admission):
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    require(git("rev-parse",BASE+"^{tree}").decode().strip()==TREE
            and subprocess.run(["git","merge-base","--is-ancestor",BASE,"HEAD"],cwd=ROOT).returncode==0,
            "accepted-base")
    allowed={"packages/ui/package.json",*CONFIG_APPEND,*NEW_SOURCE_FILES,
             *("packages/ui/scripts/"+f for f in CHANGED_OWNER_FILES)}
    changed=set(git("diff","--name-only",BASE,"HEAD","--","packages/ui","bun.lock","package.json").decode().splitlines())
    require(changed==allowed,"shared-source-manifest-or-lock-change")
    pins={}
    for name,wanted in admission["independentAcceptedPins"].items():
        require(pin(git("show",BASE+":"+name))==wanted,"independent-accepted-source:"+name)
    for name,wanted in admission["basis"]["sourcePins"].items():
        original=git("show",BASE+":"+name)
        require(pin(original)==wanted,"accepted-source-identity:"+name)
        current=read_manifest(OWNER) if name=="packages/ui/package.json" else read(ROOT/name)
        if name=="packages/ui/package.json":
            verify_menu_manifest_extension(original,current)
            require(pin(current)==admission["sourceManifestAfter"],"current-source-manifest")
        elif name in CONFIG_APPEND:
            verify_tooltip_config_extension(original,current,CONFIG_APPEND[name])
            require(pin(current)==admission["sourceConfigAfter"][name],"current-source-config")
        else:
            require(current==original,"current-source-identity:"+name)
        require(git("show","HEAD:"+name)==current,"current-source-git-identity")
        pins[name]=pin(current)
    for name,wanted in admission["newSourcePins"].items():
        require(not git("ls-tree",BASE,"--",name),"unexpected-accepted-new-source")
        raw=read(ROOT/name)
        require(pin(raw)==wanted and git("show","HEAD:"+name)==raw,"new-source-identity:"+name)
        pins[name]=wanted
    for name,wanted in admission["acceptedOwnerPins"].items():
        original=git("show",BASE+":"+name)
        require(pin(original)==wanted,"accepted-owner-procedure-identity:"+name)
        if name.rsplit("/",1)[-1] not in CHANGED_OWNER_FILES:
            require(read(ROOT/name)==original,"untouched-owner-procedure-identity:"+name)
    for name in OWNER_FILES:
        path=OWNER/"scripts"/name
        raw=read(path)
        path_name=path.relative_to(ROOT).as_posix()
        require(git("show","HEAD:"+path_name)==raw,"owner-procedure-source")
        pins[path_name]=pin(raw)
    return {"revision":git("rev-parse","HEAD").decode().strip(),
            "tree":git("rev-parse","HEAD^{tree}").decode().strip(),"pins":pins}


def admitted_source_bytes(name,admission):
    raw=read(ROOT/name)
    if name in NEW_COMPILER_FILES:
        require(pin(raw)==admission["newSourcePins"][name] and git("show","HEAD:"+name)==raw,
                "new-compiler-source-identity:"+name)
    else:
        require(raw==git("show",BASE+":"+name) and pin(raw)==admission["basis"]["sourcePins"][name],
                "compiler-original-identity:"+name)
    return raw


def compiler_environment(bun, cache, out, logs, steps, admission):
    require(__debug__,"optimized-python-refused")
    require(file_digest(bun)["sha256"]==BUN_SHA,"wrong-bun-executable")
    initial=inventory(cache)
    require(len(initial)==2822 and pin(manifest_bytes(initial))==admission["cacheInventory"],
            "approved-cache-inventory")
    home=out/"home";home.mkdir()
    copied=home/"cache"
    shutil.copytree(cache,copied,symlinks=True)
    require(inventory(copied)==initial,"copied-cache-drift")
    env={"HOME":str(home),"PATH":str(bun.parent)+":/usr/bin:/bin",
         "BUN_INSTALL_CACHE_DIR":str(copied),"LANG":"C.UTF-8","LC_ALL":"C.UTF-8",
         "TZ":"UTC","NODE_ENV":"production"}
    version,_=run([bun,"--version"],ROOT,env,logs,steps,"bun-version")
    revision,_=run([bun,"--revision"],ROOT,env,logs,steps,"bun-revision")
    require(version.decode().strip()=="1.5.0" and revision.decode().strip()=="1.5.0+9749a871a",
            "wrong-bun-version")
    return env,initial


def admitted_artifact_manifest(admission):
    source=json.loads(read_manifest(OWNER))
    manifest=artifact_manifest(admit_source_manifest(source))
    require(pin(manifest_bytes(manifest))==admission["artifactManifestForecast"],
            "admitted-artifact-manifest")
    return manifest

def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT,timeout=20)


def write(path, value):
    path.write_bytes(manifest_bytes(value))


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


def scan_js_imports(bun,path,cwd,env,logs,steps,label):
    script='console.log(JSON.stringify(new Bun.Transpiler({loader:"js"}).scanImports(await Bun.file(process.argv[1]).text())))'
    raw,_=run([bun,"-e",script,str(path)],cwd,env,logs,steps,label)
    rows=json.loads(raw)
    require(isinstance(rows,list) and all(isinstance(r,dict) and isinstance(r.get("path"),str) for r in rows),
            "actual-emitted-import-scan")
    return rows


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
        raw=admitted_source_bytes("packages/ui/src/"+name,expected)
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
            raw=admitted_source_bytes(source,expected)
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
