"""Build real narrow WASM003 bootstrap into a fresh external receipt directory.

Exact clean source, pinned tools/lock, private generated pair and independent
expected artifact record. Browser runtime is never inferred from compilation.
"""
from __future__ import annotations
import argparse
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import tomllib
from pathlib import Path
from typing import Any

ROOT=Path(__file__).resolve().parents[1]
SPEC=importlib.util.spec_from_file_location("artifact_verifier",ROOT/"scripts/verify-wasm-bootstrap-artifacts.py")
V=importlib.util.module_from_spec(SPEC);SPEC.loader.exec_module(V)
PLAN=V.PLAN
def hfile(path:Path)->str:
    h=hashlib.sha256()
    with path.open("rb") as f:
        while b:=f.read(1048576):h.update(b)
    return h.hexdigest()
def write(path:Path,value:Any)->None:
    path.write_text(json.dumps(value,ensure_ascii=False,indent=2,sort_keys=True)+"\n")
def call(argv:list[str],cwd:Path=ROOT,env:dict[str,str]|None=None)->str:
    return subprocess.check_output(argv,cwd=cwd,env=env,stderr=subprocess.STDOUT,timeout=60).decode().strip()
def state()->dict[str,str]:
    top=Path(call(["git","rev-parse","--show-toplevel"])).resolve()
    if top!=ROOT or call(["git","status","--porcelain=v1","--untracked-files=all"]):
        raise RuntimeError("dirty-or-wrong-source")
    return {"sourceRevision":call(["git","rev-parse","HEAD"]),"sourceTree":call(["git","rev-parse","HEAD^{tree}"]),"cargoLockSha256":hfile(ROOT/"Cargo.lock"),
            "bunLockSha256":hfile(ROOT/"bun.lock"),"rustToolchainConfigSha256":hfile(ROOT/"rust-toolchain.toml"),
            "gitConfigSha256":hashlib.sha256(subprocess.check_output(["git","config","--local","--null","--list"],cwd=ROOT)).hexdigest()}
def copy_registry(source:Path,dest:Path)->None:
    for name in ("cache","index"):
        p=source/"registry"/name
        if not p.is_dir() or p.is_symlink() or any(x.is_symlink() for x in p.rglob("*")):
            raise RuntimeError("verified-cargo-cache-prerequisite")
        shutil.copytree(p,dest/"registry"/name)
def archive_check(home:Path)->list[dict[str,Any]]:
    lock=tomllib.loads((ROOT/"Cargo.lock").read_text());rows=[]
    for package in lock["package"]:
        if "source" not in package:continue
        if package["source"]!="registry+https://github.com/rust-lang/crates.io-index":raise RuntimeError("unknown-package-source")
        name,version=package["name"],package["version"]
        files=list(home.glob(f"registry/cache/*/{name}-{version}.crate"))
        if len(files)!=1 or hfile(files[0])!=package["checksum"]:raise RuntimeError("locked-archive-mismatch")
        rows.append({"name":name,"version":version,"sha256":package["checksum"],"sizeBytes":files[0].stat().st_size})
    family={p["name"]:p["version"] for p in rows if p["name"].startswith("wasm-bindgen")}
    if family!={k:"0.2.131" for k in ("wasm-bindgen","wasm-bindgen-macro","wasm-bindgen-macro-support","wasm-bindgen-shared")}:
        raise RuntimeError("wasm-bindgen-lock-mismatch")
    return rows
def step(argv:list[str],log:Path,env:dict[str,str])->dict[str,Any]:
    with log.open("wb") as f:
        rc=subprocess.run(argv,cwd=ROOT,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=900).returncode
    result={"command":argv,"exitCode":rc,"log":log.name,"logSha256":hfile(log)}
    if rc!=0:raise RuntimeError("build-step-failed")
    return result
def artifact(kind:str,path:Path,base:Path)->dict[str,Any]:
    if not path.is_file() or path.is_symlink() or base.resolve() not in path.resolve().parents or path.stat().st_size<=0:
        raise RuntimeError("artifact-identity")
    return {"kind":kind,"path":path.relative_to(base).as_posix(),"sizeBytes":path.stat().st_size,"sha256":hfile(path)}
def main(*, parity_fixture: bool = False, boundary_cost_fixture: bool = False)->int:
    if parity_fixture and boundary_cost_fixture:raise RuntimeError("exclusive-fixture-scope")
    p=argparse.ArgumentParser(description="Build the isolated WASM-011 measurement-only artifact." if boundary_cost_fixture else "Build the isolated sealed synthetic WASM-010 verification artifact only." if parity_fixture else __doc__)
    for n in ("receipt-dir","toolchain-dir","wasm-bindgen-bin","bun-bin","cargo-cache-dir"):
        p.add_argument("--"+n,type=Path,required=True)
    if not parity_fixture and not boundary_cost_fixture:
        p.add_argument("--scope",choices=V.ALL_SCOPES,default=V.SCOPES[0])
    a=p.parse_args()
    PLAN=V.boundary_cost_fixture_plan() if boundary_cost_fixture else V.parity_fixture_plan() if parity_fixture else V.plan_for_scope(a.scope)
    scope=PLAN["staticManifest"]["scope"]
    out=a.receipt_dir.resolve()
    if out.exists() or out==ROOT or ROOT in out.parents:raise SystemExit("fresh receipt directory outside repository required")
    out.mkdir(parents=False)
    receipt={"schema":"solace.browser-build-receipt.v1","mode":"browser-artifact-build","status":"Fail",
             "sourceRevision":None,"targetTriple":"wasm32-unknown-unknown","browserRuntimeStatus":"Not run","artifacts":[]}
    before=None
    try:
        overrides=sorted(k for k in os.environ if k in {"RUSTC","RUSTDOC","RUSTFLAGS","RUSTDOCFLAGS","RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","CC","CXX","AR","RANLIB","LD","AS","CFLAGS","CXXFLAGS","CPPFLAGS","LDFLAGS","LD_PRELOAD","LD_LIBRARY_PATH","MAKEFLAGS"} or k.startswith(("RUSTUP_","CARGO_","GIT_","BUN_","SOLACE_BOOTSTRAP_","DYLD_","PKG_CONFIG_","CMAKE_")))
        if overrides:
            receipt["reason"]="ambient-overrides";receipt["overrideNames"]=overrides
            write(out/"browser-build-receipt.json",receipt);return 2
        before=state();receipt.update({k:v for k,v in before.items() if k!="gitConfigSha256"})
        bin_dir=a.toolchain_dir.resolve();rustc=bin_dir/"rustc";cargo=bin_dir/"cargo"
        bun=a.bun_bin.resolve();bindgen=a.wasm_bindgen_bin.resolve()
        std_dir=Path(call([str(rustc),"--print","target-libdir","--target","wasm32-unknown-unknown"]))
        if not std_dir.is_dir():raise RuntimeError("wasm-target-prerequisite")
        std_rows=[{"name":f.name,"bytes":f.stat().st_size,"sha256":hfile(f)} for f in sorted(std_dir.iterdir()) if f.is_file()]
        if not std_rows:raise RuntimeError("wasm-target-prerequisite")
        std_identity=hashlib.sha256((json.dumps(std_rows,sort_keys=True,separators=(",",":"))+"\n").encode()).hexdigest()
        cc=Path("/usr/bin/cc").resolve()
        tools={"hostCcVersion":call(["/usr/bin/cc","--version"]).splitlines()[0],"hostCcBinarySha256":hfile(cc),"targetStdTreeSha256":std_identity,"rustcExact":call([str(rustc),"-Vv"]),"cargoExact":call([str(cargo),"-Vv"]),"bunExact":call([str(bun),"--revision"]),
               "wasmBindgenCLI":call([str(bindgen),"--version"]).removeprefix("wasm-bindgen "),
               "wasmBindgenCrate":"0.2.131","targetTriple":"wasm32-unknown-unknown","profile":"release",
               "rustcBinarySha256":hfile(rustc),"cargoBinarySha256":hfile(cargo),"bunBinarySha256":hfile(bun),"wasmBindgenBinarySha256":hfile(bindgen)}
        if tools!=PLAN["expectedToolIdentity"]:raise RuntimeError("exact-producer-tool-mismatch")
        receipt["targetStdFileCount"]=len(std_rows)
        receipt["buildTools"]={"bun":"1.5.0","rustc":"1.101.0","cargo":"1.101.0","wasmBindgenCli":"0.2.131"}
        static=PLAN["staticManifest"]
        inputs={**{k:v for k,v in before.items() if k!="gitConfigSha256"},**tools,
                 "cargoFlags":PLAN["cargoFlags"],"generatorMode":"web","generatorFlags":PLAN["generatorFlags"],
                 "bootstrapScope":static["scope"],"abiRevision":static["abiRevision"],"wireKind":static["wireKind"],
                 "wireRevision":static["wireRevision"],"actualFamilies":static["actualFamilies"]}
        V.validate_inputs(inputs,PLAN)
        pair=hashlib.sha256(V.canonical(inputs)).hexdigest()
        env=dict(os.environ);home=out/"home";home.mkdir();ch=out/"cargo-home";ch.mkdir()
        copy_registry(a.cargo_cache_dir.resolve(),ch);receipt["lockedArchives"]=archive_check(ch)
        target=out/"target"
        env.update({"HOME":str(home),"XDG_CACHE_HOME":str(out/"xdg-cache"),"CARGO_HOME":str(ch),"CARGO_TARGET_DIR":str(target),
                    "PATH":str(bin_dir)+os.pathsep+"/usr/bin:/bin","RUSTC":str(rustc),"RUSTDOC":str(bin_dir/"rustdoc"),
                    "CARGO_TERM_COLOR":"never","SOLACE_BOOTSTRAP_BUILD_PAIR":pair,"SOLACE_BOOTSTRAP_SOURCE_REVISION":before["sourceRevision"],"SOLACE_BOOTSTRAP_SCOPE":static["scope"]})
        receipt["steps"]=[step([str(cargo),"build",*PLAN["cargoFlags"]],out/"cargo-build.log",env)]
        raw=target/"wasm32-unknown-unknown"/"release"/"solace_wasm.wasm"
        if not raw.is_file() or raw.stat().st_size>V.MAX_BYTES or raw.open("rb").read(8)!=b"\x00asm\x01\x00\x00\x00":raise RuntimeError("raw-wasm-artifact")
        producer=out/"producer";producer.mkdir();raw_copy=producer/"raw-solace-wasm.wasm";shutil.copyfile(raw,raw_copy)
        dist=out/"dist";generated=dist/"generated";generated.mkdir(parents=True)
        receipt["steps"].append(step([str(bindgen),*PLAN["generatorFlags"],"--out-dir",str(generated),str(raw_copy)],out/"wasm-bindgen.log",env))
        handle_profile=scope==V.SCOPES[1];dispatch_profile=scope==V.SCOPES[2];patch_profile=scope==V.SCOPES[3];exchange_profile=scope==V.SCOPES[4]
        if boundary_cost_fixture:
            # Derive only the separately selected measurement artifact from
            # the exact reviewed, byte-identical actual ABI5 owner wrapper.
            spec=importlib.util.spec_from_file_location("boundary_wrapper",ROOT/"scripts/derive-wasm-boundary-cost-wrapper.py")
            derive=importlib.util.module_from_spec(spec);spec.loader.exec_module(derive)
            wrapper, declaration=derive.derive((ROOT/"crates/solace-wasm/browser/bootstrap.mjs").read_bytes(),
                (ROOT/"crates/solace-wasm/browser/exchange.d.mts").read_bytes(),PLAN,pair,before["sourceRevision"])
            (dist/"solace-bootstrap.mjs").write_bytes(wrapper)
            (dist/"solace-bootstrap.d.mts").write_bytes(declaration)
        elif scope==V.HISTORY_SCOPE:
            # Sole explicit ordinary history opt-in; legacy artifact
            # templates are unchanged and never select this feature.
            spec=importlib.util.spec_from_file_location("history_wrapper",ROOT/"scripts/derive-wasm-history-wrapper.py")
            derive=importlib.util.module_from_spec(spec);spec.loader.exec_module(derive)
            wrapper,declaration=derive.derive((ROOT/"crates/solace-wasm/browser/bootstrap.mjs").read_bytes(),
                (ROOT/"crates/solace-wasm/browser/exchange.d.mts").read_bytes(),PLAN,pair,before["sourceRevision"])
            (dist/"solace-bootstrap.mjs").write_bytes(wrapper)
            (dist/"solace-bootstrap.d.mts").write_bytes(declaration)
        elif parity_fixture:
            # Separate, test-only loader, never a product bridge wrapper.
            loader_dir=ROOT/"tests/browser/wasm"
            template=(loader_dir/"parity-fixture-loader.mjs").read_text()
            if any(template.count(token)!=1 for token in ("__SOLACE_BUILD_PAIR__","__SOLACE_SOURCE_REVISION__")):raise RuntimeError("wrapper-template-identity")
            (dist/"solace-bootstrap.mjs").write_text(template.replace("__SOLACE_BUILD_PAIR__",pair).replace("__SOLACE_SOURCE_REVISION__",before["sourceRevision"]))
            shutil.copyfile(loader_dir/"parity-fixture-loader.d.mts",dist/"solace-bootstrap.d.mts")
        else:
            template=(ROOT/"crates/solace-wasm/browser/bootstrap.mjs").read_text()
            if any(template.count(token)!=1 for token in ("__SOLACE_BUILD_PAIR__","__SOLACE_SOURCE_REVISION__","__SOLACE_HANDLE_PROFILE__")):raise RuntimeError("wrapper-template-identity")
            profile="exchange" if exchange_profile else "patches" if patch_profile else "dispatch" if dispatch_profile else "handles" if handle_profile else "bootstrap"
            (dist/"solace-bootstrap.mjs").write_text(template.replace("__SOLACE_BUILD_PAIR__",pair).replace("__SOLACE_SOURCE_REVISION__",before["sourceRevision"]).replace("__SOLACE_HANDLE_PROFILE__",profile))
            shutil.copyfile(ROOT/"crates/solace-wasm/browser"/(profile+".d.mts"),dist/"solace-bootstrap.d.mts")
        rows=[artifact(kind,dist/path,dist) for kind,path in PLAN["artifactPaths"].items()]
        manifest={**static,"buildPairId":pair,"buildInputs":inputs,"artifacts":rows}
        V.validate_manifest(manifest,PLAN);raw_manifest=V.canonical(manifest)
        (dist/"artifact-manifest.json").write_bytes(raw_manifest)
        approved={"schema":V.approved_schema(PLAN),"manifestSha256":hashlib.sha256(raw_manifest).hexdigest(),"manifestSizeBytes":len(raw_manifest),"manifest":manifest}
        expected=out/"approved-build-candidate.json";expected.write_bytes(V.canonical(approved))
        # Trusted local clean producer record, independent path from artifact
        # bytes; fixture host authorizes exact record before wrapper execution.
        verified=V.verify(dist,expected,PLAN)
        after=state()
        if after!=before:raise RuntimeError("source-or-git-config-changed")
        receipt["artifacts"]=[artifact(k,dist/p,out) for k,p in PLAN["artifactPaths"].items()]+[artifact("artifact-manifest",dist/"artifact-manifest.json",out),artifact("raw-rust-wasm",raw_copy,out)]
        receipt["manifestSha256"]=approved["manifestSha256"];receipt["buildPairId"]=pair
        receipt["expectedRecordSha256"]=hfile(expected);receipt["independentByteCheck"]=verified
        receipt["status"]="Pass";receipt["scope"]="actual clean emitted WASM015 ordinary explicit local history replay artifacts; browser runtime Not run" if scope==V.HISTORY_SCOPE else "actual clean emitted WASM011 measurement-only equivalent artifact; browser runtime Not run" if boundary_cost_fixture else "actual clean emitted WASM010 sealed synthetic verification-only artifact; browser runtime Not run" if parity_fixture else "actual clean emitted WASM007 explicit snapshot/portable exchange artifacts; browser runtime Not run" if exchange_profile else "actual clean emitted WASM006 compact patch artifacts; browser runtime Not run" if patch_profile else "actual clean emitted WASM005 bounded dispatch control artifacts; browser runtime Not run" if dispatch_profile else "actual clean emitted WASM004 handle lifecycle artifacts; browser runtime Not run" if handle_profile else "actual clean emitted WASM003 bootstrap artifacts; browser runtime Not run"
    except (RuntimeError,OSError,ValueError,subprocess.SubprocessError,V.Refusal) as e:
        receipt["reason"]=e.code if isinstance(e,V.Refusal) else str(e) if isinstance(e,RuntimeError) else type(e).__name__
        receipt["artifacts"]=[];receipt["status"]="Fail"
    finally:
        write(out/"browser-build-receipt.json",receipt)
    print(json.dumps({"status":receipt["status"],"sourceRevision":receipt["sourceRevision"],"browserRuntimeStatus":"Not run","artifactCount":len(receipt["artifacts"]),"reason":receipt.get("reason")}))
    return 0 if receipt["status"]=="Pass" else 2
if __name__=="__main__":raise SystemExit(main())
